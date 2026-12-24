#!/usr/bin/env bash
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/.." && pwd)

usage() {
    cat <<EOF
Usage: quality/run.sh --release <tag> [options]
       quality/run.sh --deb <file.deb> --label <label> [options]
       quality/run.sh --binary <RapidRAW binary> --label <label> [options]

Options:
  --providers <list>   cpu,gpu,half,migraphx (default all)
  --cases <list>       case ids from cases.tsv (default all)
  --images <list>      image ids from images.tsv (default all)
  --baseline <label>   label to compare against (default: previous release)
  --no-analyze         only run the exports

Environment:
  QUALITY_WORK          work directory for downloads and outputs (default quality/work)
  QUALITY_LOCAL_IMAGES  directory holding the images marked "local" in images.tsv
  QUALITY_LOCK          file to flock while a case runs, to share the GPU (optional)
  QUALITY_MIGRAPHX      directory with AMD's onnxruntime-ep-migraphx plugin (pip install --target);
                        without it the migraphx runs are skipped
  QUALITY_REPO          GitHub repository of the releases (default CyberTimon/RapidRAW)
EOF
    exit 2
}

mode= tag= source= label= providers=cpu,gpu,half,migraphx only_cases= only_images= baseline= analyze=1
while [ $# -gt 0 ]; do
    case $1 in
        --release) mode=release tag=$2; shift 2 ;;
        --deb) mode=deb source=$(realpath "$2"); shift 2 ;;
        --binary) mode=binary source=$(realpath "$2"); shift 2 ;;
        --label) label=$2; shift 2 ;;
        --providers) providers=$2; shift 2 ;;
        --cases) only_cases=$2; shift 2 ;;
        --images) only_images=$2; shift 2 ;;
        --baseline) baseline=$2; shift 2 ;;
        --no-analyze) analyze=0; shift ;;
        *) usage ;;
    esac
done
[ -n "$mode" ] || usage
[ "$mode" = release ] && label=${label:-$tag}
[ -n "$label" ] || usage

work=$(realpath -m "${QUALITY_WORK:-$here/work}")
github_repo=${QUALITY_REPO:-CyberTimon/RapidRAW}
run_dir=$work/runs/$label
models=$work/models
mkdir -p "$work/images" "$run_dir" "$models"

listed() { [ -z "$1" ] || [[ ",$1," == *",$2,"* ]]; }

sha_ok() { echo "$1  $2" | sha256sum -c --quiet - >/dev/null 2>&1; }

fetch_images() {
    chmod u+w "$work/images"
    while IFS=$'\t' read -r id file sha src _; do
        [[ -z $id || $id == \#* ]] && continue
        local dest=$work/images/$file
        [ -f "$dest" ] && continue
        if [ "$src" = local ]; then
            if [ ! -f "${QUALITY_LOCAL_IMAGES:-/nonexistent}/$file" ]; then
                echo "Skipping $id: $file not found in QUALITY_LOCAL_IMAGES" >&2
                continue
            fi
            cp "$QUALITY_LOCAL_IMAGES/$file" "$dest.part"
        else
            curl -fsSL -g -o "$dest.part" "${src// /%20}"
        fi
        if ! sha_ok "$sha" "$dest.part"; then
            rm -f "$dest.part"
            echo "Checksum mismatch for $file" >&2
            exit 1
        fi
        chmod a-w "$dest.part"
        mv "$dest.part" "$dest"
    done < "$here/images.tsv"
    chmod a-w "$work/images"
}

image_file() { awk -F'\t' -v id="$1" '$1 == id { print $2 }' "$here/images.tsv"; }

all_images() { awk -F'\t' '$1 !~ /^#/ && $1 != "" { print $1 }' "$here/images.tsv"; }

meta=$run_dir/meta.env
: > "$meta"
put() { printf '%s=%s\n' "$1" "$2" >> "$meta"; }

put label "$label"
put kind "$mode"
put date "$(date -u +%Y-%m-%dT%H:%M:%SZ)"
put suite_commit "$(git -C "$repo" rev-parse --short HEAD 2>/dev/null || echo unknown)"
put host_kernel "$(uname -r)"
put host_cpu "$(awk -F': ' '/model name/ { print $2; exit }' /proc/cpuinfo)"
put power_profile "$(powerprofilesctl get 2>/dev/null || echo unknown)"
[ -n "$baseline" ] && put baseline "$baseline"

container_image=
binary=
case $mode in
    release | deb)
        ctx=$work/packages/$label
        mkdir -p "$ctx"
        if [ "$mode" = release ]; then
            put tag "$tag"
            asset=$(gh api "repos/$github_repo/releases/tags/$tag" \
                -q '.assets[] | select(.name | test("^[0-9]*_?RapidRAW_.*ubuntu-24.04_amd64\\.deb$")) | "\(.name) \(.digest)"' | head -n1)
            [ -n "$asset" ] || { echo "No ubuntu-24.04 amd64 .deb in $tag" >&2; exit 1; }
            name=${asset% *}
            digest=${asset#* sha256:}
            if [ ! -f "$ctx/rapidraw.deb" ] || ! sha_ok "$digest" "$ctx/rapidraw.deb"; then
                rm -f "$ctx/rapidraw.deb"
                gh release download -R "$github_repo" "$tag" -p "$name" -O "$ctx/rapidraw.deb.part"
                sha_ok "$digest" "$ctx/rapidraw.deb.part" || { echo "Digest mismatch for $name" >&2; exit 1; }
                mv "$ctx/rapidraw.deb.part" "$ctx/rapidraw.deb"
            fi
            put package "$name"
        else
            cp "$source" "$ctx/rapidraw.deb"
            put package "$(basename "$source")"
        fi
        put package_sha256 "$(sha256sum "$ctx/rapidraw.deb" | cut -d' ' -f1)"
        container_image=localhost/rapidraw-quality:$(echo "$label" | tr -c 'a-zA-Z0-9_.\n-' '-')
        podman build -q -f "$here/Containerfile" -t "$container_image" "$ctx" > /dev/null
        put container_base "$(podman image inspect docker.io/library/ubuntu:24.04 --format '{{.Digest}}' 2>/dev/null || echo unknown)"
        put app_version "$(podman run --rm "$container_image" dpkg-query -W -f '${Version}' rapid-raw)"
        put mesa "$(podman run --rm "$container_image" dpkg-query -W -f '${Version}' mesa-vulkan-drivers)"
        features=$(podman run --rm "$container_image" bash -c \
            'for f in "$@"; do grep -q -a -F "$f" /usr/bin/RapidRAW && echo "$f"; done; true' _ \
            $(awk -F'\t' '$1 !~ /^#/ && $4 != "-" { print $4 }' "$here/cases.tsv" | sort -u) libonnxruntime_providers_webgpu.so aiHalfPrecision aiMigraphx)
        ;;
    binary)
        binary=$source
        put binary "$(basename "$binary")"
        put binary_sha256 "$(sha256sum "$binary" | cut -d' ' -f1)"
        features=$(for f in $(awk -F'\t' '$1 !~ /^#/ && $4 != "-" { print $4 }' "$here/cases.tsv" | sort -u) libonnxruntime_providers_webgpu.so aiHalfPrecision aiMigraphx; do
            grep -q -a -F "$f" "$binary" && echo "$f"; done || true)
        ;;
esac
put features "$(echo $features | tr ' ' ',')"

fetch_images

settings_for() {
    case $1 in
        cpu) echo '{"aiGpuAcceleration": false, "rawDecoding": "cpu"}' ;;
        gpu) echo '{"aiGpuAcceleration": true}' ;;
        half) echo '{"aiGpuAcceleration": true, "aiHalfPrecision": true}' ;;
        migraphx) echo '{"aiGpuAcceleration": true, "aiHalfPrecision": true, "aiMigraphx": true}' ;;
    esac
}

supported() {
    case $1 in
        cpu | gpu) return 0 ;;
        half) grep -q -x aiHalfPrecision <<< "$features" ;;
        migraphx) grep -q -x aiMigraphx <<< "$features" && [ -n "${QUALITY_MIGRAPHX:-}" ] ;;
    esac
}

run_case() {
    local provider=$1 case_id=$2 image_id=$3 args=$4 adjustments=$5
    local file
    file=$(image_file "$image_id")
    [ -f "$work/images/$file" ] || return 0
    local dir=$run_dir/$provider/$case_id/$image_id
    local ext
    ext=$(awk '{ for (i = 1; i < NF; i++) if ($i == "--format") print $(i + 1) }' <<< "$args")
    ext=${ext/jpeg/jpg}
    ext=${ext:-jpg}
    grep -qs '^exit 0$' "$dir/timing" && return 0
    rm -rf "$dir"
    local data=$dir/profile/data/io.github.CyberTimon.RapidRAW
    mkdir -p "$data/models" "$dir/out"
    find "$models" -maxdepth 1 -type f -exec ln {} "$data/models/" \;
    settings_for "$provider" > "$data/settings.json"
    local mounts=()
    if [ "$provider" = migraphx ]; then
        local compiled=$work/migraphx-cache/$label
        local cache=$dir/profile/cache/io.github.CyberTimon.RapidRAW
        mkdir -p "$compiled" "$cache/migraphx" "$data/migraphx"
        mounts=(--device /dev/kfd --group-add keep-groups
            -v "$(realpath "$QUALITY_MIGRAPHX"):/case/profile/data/io.github.CyberTimon.RapidRAW/migraphx:ro"
            -v "$compiled:/case/profile/cache/io.github.CyberTimon.RapidRAW/migraphx")
        if [ -z "$container_image" ]; then
            rmdir "$cache/migraphx" "$data/migraphx"
            ln -s "$compiled" "$cache/migraphx"
            ln -s "$(realpath "$QUALITY_MIGRAPHX")" "$data/migraphx"
        fi
    fi
    printf '%s\n' "$adjustments" > "$dir/adjustments.json"
    local out=${file%.*}.$ext
    echo "  $provider $case_id $image_id"
    if [ -n "$container_image" ]; then
        # shellcheck disable=SC2086
        podman run --rm --device /dev/dri "${mounts[@]}" \
            -v "$work/images:/images:ro" -v "$dir:/case" -v "$here/exec-case.sh:/exec-case.sh:ro" \
            "$container_image" /exec-case.sh /case \
            /usr/bin/RapidRAW export "/images/$file" --output "/case/out/$out" $args --adjustments /case/adjustments.json \
            || echo "  podman exited with $?" >&2
    else
        # shellcheck disable=SC2086
        "$here/exec-case.sh" "$dir" \
            "$binary" export "$work/images/$file" --output "$dir/out/$out" $args --adjustments "$dir/adjustments.json"
    fi
    cp "$data/settings.json" "$dir/settings.json" 2>/dev/null || true
    cat "$data"/logs/*.log > "$dir/app.log" 2>/dev/null || true
    find "$data/models" -maxdepth 1 -type f -links 1 ! -name '.*' ! -name '*.json' -exec ln -f {} "$models/" \;
    (cd "$data/models" && find . -maxdepth 1 -type f ! -name '.*' ! -name '*.json' -printf '%f %s\n' | sort) > "$dir/models.txt"
    rm -rf "$dir/profile"
}

pending() {
    local provider=$1 case_id=$2 image_id
    for image_id in ${3//,/ }; do
        listed "$only_images" "$image_id" || continue
        [ -f "$work/images/$(image_file "$image_id")" ] || continue
        grep -qs '^exit 0$' "$run_dir/$provider/$case_id/$image_id/timing" || return 0
    done
    return 1
}

if [ -n "${QUALITY_LOCK:-}" ]; then exec 9>> "$QUALITY_LOCK"; fi
echo "Running $label in $run_dir"
while IFS=$'\t' read -r case_id images case_providers requires args adjustments; do
    [[ -z $case_id || $case_id == \#* ]] && continue
    listed "$only_cases" "$case_id" || continue
    if [ "$requires" != - ] && ! grep -q -x -F "$requires" <<< "$features"; then
        echo "  $case_id: not supported by $label"
        continue
    fi
    [ "$images" = '*' ] && images=$(all_images | paste -sd,)
    for provider in ${providers//,/ }; do
        listed "$case_providers" "$provider" || continue
        supported "$provider" || continue
        pending "$provider" "$case_id" "$images" || continue
        if [ -n "${QUALITY_LOCK:-}" ]; then flock 9; fi
        for image_id in ${images//,/ }; do
            listed "$only_images" "$image_id" || continue
            compiled=$work/migraphx-cache/$label/$case_id.done
            if [ "$provider" = migraphx ] && [ ! -f "$compiled" ]; then
                run_case "$provider" "$case_id" "$image_id" "$args" "$adjustments"
                cp "$run_dir/$provider/$case_id/$image_id/timing" "$compiled"
                rm -rf "${run_dir:?}/$provider/$case_id/$image_id"
            fi
            run_case "$provider" "$case_id" "$image_id" "$args" "$adjustments"
        done
        if [ -n "${QUALITY_LOCK:-}" ]; then flock -u 9; fi
    done
done < "$here/cases.tsv"

if [ "$analyze" = 1 ]; then
    "$here/analyze.sh" --label "$label" ${baseline:+--baseline "$baseline"}
fi
