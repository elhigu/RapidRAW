//! Replaces `ConvTranspose` layers with `Conv` layers that compute the same result, because ONNX
//! Runtime runs `Conv` much faster on x86-64 CPUs (NCHWc kernels) and on WebGPU (a tiled matrix
//! multiply). `optimized_model` does this in memory when a model is loaded, only where it was
//! measured to help. The denoise model, the SAM3 image encoder and MoGe have such layers.
//!
//! One 504×504 denoise tile with the original and the rewritten model ((CI) rows were measured on
//! GitHub Actions runners, DirectML is not tested):
//!
//! ```text
//! Hardware, OS                Runs on  ORT   Original  Rewritten  Used
//! Ryzen AI 9 HX 375, Linux    CPU      1.24  0.84 s    0.72 s     yes
//! Radeon 890M, Linux          WebGPU   1.24  1.72 s    0.35 s     yes
//! Xeon 6975P, Linux (CI)      CPU      1.22  1.26 s    0.95 s     yes
//! Core i7-8700B, macOS (CI)   CPU      1.22  2.86 s    2.15 s     yes
//! EPYC 7763, Windows (CI)     CPU      1.22  2.42 s    2.30 s     yes
//! Neoverse-N2, Linux (CI)     CPU      1.22  1.99 s    1.97 s     no
//! Cobalt 100, Windows (CI)    CPU      1.32  2.02 s    2.00 s     no
//! Apple M2 Pro, macOS (CI)    CPU      1.22  2.04 s    2.42 s     no
//! Apple M2 Pro, macOS (CI)    CoreML   1.32  0.45 s    0.44 s     no
//! Core i7-8700B, macOS (CI)   CoreML   1.22  2.08 s    1.86 s     no
//! ```
//!
//! How:
//! - A `ConvTranspose` that doesn't upscale (stride 1) is a `Conv` with the kernel flipped, the
//!   first two weight axes swapped (`ConvTranspose` stores them as input, output channel and
//!   `Conv` as output, input channel) and padding `k - 1 - p`.
//! - A `ConvTranspose` that upscales by its kernel size (stride equal to the kernel, no padding)
//!   turns each input pixel into its own block of output pixels, so it is a 1×1 `Conv` with one
//!   output channel per channel and block position, followed by `DepthToSpace`. This is slower on
//!   CPUs, so it's only used for WebGPU.
//!
//! Every output pixel still gets the same products added together, only in a different order, so
//! the result changes only by float rounding: at most 3.6e-7 on a denoise tile on the CPU, and not
//! at all on WebGPU. Layers with groups, dilations, output padding, automatic padding or shared
//! weights are left as they are.
//!
//! Half precision (an opt-in setting, WebGPU only): float weights become 16-bit floats, casts are
//! added at the model's inputs and outputs, and the values in `half_precision_except` are cast
//! back to 32 bits right after the layer that makes them. A denoise tile on the Radeon 890M takes
//! 0.29 s instead of 0.36 s, and the output changes by at most 0.33% of its range.
//!
//! Full precision (WebGPU only) turns a half precision model into a float32 one, as WebGPU runs
//! half precision layers in half precision where the CPU computes them in float32. The inpainting
//! model builds its Fourier transform matrices from angles up to about 30000, which half precision
//! rounds by up to 8, so on WebGPU its output differs from the CPU's by up to 77 of 255; in float32
//! it matches the CPU's within 0.001.
//!
//! BiRefNet (foreground masks) gets two more rewrites, which let it run on WebGPU at all and make
//! it faster on CPUs too:
//! - Its patch step splits the image into up to 32×32 pieces and concatenates them, more buffers
//!   than a WebGPU shader may use. The same is a `Reshape`, a `Transpose` and a `Reshape`.
//! - Its exported deformable convolutions gather the four neighbours of every sampling point with
//!   `GatherND`, lay the samples out as an image k times larger and run a stride-k `Conv` over it.
//!   The same is a bilinear `GridSample` times the modulation and a `MatMul` with the weights.
//!
//! ```text
//! One 1024×1024 mask (ORT 1.25)  Original  Rewritten
//! Ryzen AI 9 HX 375, Linux, CPU  6.4 s     3.3 s
//! Radeon 890M, Linux, WebGPU     fails     1.2 s
//! ```
//!
//! On a demo photo 37 of the 1M mask values differ from the original model's on the CPU, and 254
//! on WebGPU, each by one step of 255.
//!
//! Model inputs that the app always feeds the same value (`CONSTANT_INPUTS`) are turned into
//! constants as well, so ONNX Runtime can work out the shapes that depend on them when the model is
//! loaded. With MoGe's `num_tokens` as an input, 293 small shape nodes ran on the CPU between the
//! WebGPU kernels for every image; as a constant, and with the image size fixed for the session,
//! all of MoGe runs on WebGPU.

use crate::ai::processing::NORMAL_NUM_TOKENS;
use anyhow::{Result, anyhow, bail, ensure};
use half::f16;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

const CONSTANT_INPUTS: [(&str, i64); 1] = [("num_tokens", NORMAL_NUM_TOKENS)];

const MODEL_GRAPH: u32 = 7;
const MODEL_OPSET_IMPORT: u32 = 8;
const OPSET_DOMAIN: u32 = 1;
const OPSET_VERSION: u32 = 2;
const GRAPH_NODE: u32 = 1;
const GRAPH_INITIALIZER: u32 = 5;
const GRAPH_INPUT: u32 = 11;
const GRAPH_OUTPUT: u32 = 12;
const GRAPH_VALUE_INFO: u32 = 13;
const TENSOR_TYPE_SHAPE: u32 = 2;
const SHAPE_DIM: u32 = 1;
const NODE_INPUT: u32 = 1;
const NODE_OUTPUT: u32 = 2;
const NODE_NAME: u32 = 3;
const NODE_OP_TYPE: u32 = 4;
const NODE_ATTRIBUTE: u32 = 5;
const ATTRIBUTE_NAME: u32 = 1;
const ATTRIBUTE_I: u32 = 3;
const ATTRIBUTE_S: u32 = 4;
const ATTRIBUTE_T: u32 = 5;
const ATTRIBUTE_INTS: u32 = 8;
const ATTRIBUTE_TYPE: u32 = 20;
const ATTRIBUTE_TYPE_INT: i64 = 2;
const ATTRIBUTE_TYPE_STRING: i64 = 3;
const ATTRIBUTE_TYPE_TENSOR: i64 = 4;
const ATTRIBUTE_TYPE_GRAPH: i64 = 5;
const ATTRIBUTE_TYPE_INTS: i64 = 7;
const ATTRIBUTE_TYPE_GRAPHS: i64 = 10;
const TENSOR_DIMS: u32 = 1;
const TENSOR_DATA_TYPE: u32 = 2;
const TENSOR_INT64_DATA: u32 = 7;
const TENSOR_NAME: u32 = 8;
const TENSOR_RAW_DATA: u32 = 9;
const VALUE_INFO_NAME: u32 = 1;
const VALUE_INFO_TYPE: u32 = 2;
const TYPE_TENSOR: u32 = 1;
const TENSOR_TYPE_ELEM_TYPE: u32 = 1;
const FLOAT: u64 = 1;
const FLOAT16: u64 = 10;
const INT64: u64 = 7;

#[derive(Clone, Copy)]
enum Value<'a> {
    Varint(u64),
    Bytes(&'a [u8]),
    Fixed,
}

struct Field<'a> {
    number: u32,
    value: Value<'a>,
    raw: &'a [u8],
}

fn read_varint(buf: &[u8], pos: &mut usize) -> Result<u64> {
    let mut value = 0u64;
    for shift in (0..64).step_by(7) {
        let byte = *buf.get(*pos).ok_or_else(|| anyhow!("truncated varint"))?;
        *pos += 1;
        value |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return Ok(value);
        }
    }
    bail!("varint is too long")
}

fn fields(buf: &[u8]) -> Result<Vec<Field<'_>>> {
    let mut pos = 0;
    let mut out = Vec::new();
    while pos < buf.len() {
        let start = pos;
        let key = read_varint(buf, &mut pos)?;
        let value = match key & 7 {
            0 => Value::Varint(read_varint(buf, &mut pos)?),
            1 | 5 => {
                pos += if key & 7 == 1 { 8 } else { 4 };
                ensure!(pos <= buf.len(), "truncated fixed-size field");
                Value::Fixed
            }
            2 => {
                let len = read_varint(buf, &mut pos)? as usize;
                let bytes = buf
                    .get(pos..pos + len)
                    .ok_or_else(|| anyhow!("truncated length-delimited field"))?;
                pos += len;
                Value::Bytes(bytes)
            }
            wire_type => bail!("unsupported protobuf wire type {}", wire_type),
        };
        out.push(Field {
            number: (key >> 3) as u32,
            value,
            raw: &buf[start..pos],
        });
    }
    Ok(out)
}

fn put_varint(out: &mut Vec<u8>, mut value: u64) {
    while value >= 0x80 {
        out.push(value as u8 | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

fn put_bytes(out: &mut Vec<u8>, number: u32, bytes: &[u8]) {
    put_varint(out, u64::from(number) << 3 | 2);
    put_varint(out, bytes.len() as u64);
    out.extend_from_slice(bytes);
}

fn put_int(out: &mut Vec<u8>, number: u32, value: i64) {
    put_varint(out, u64::from(number) << 3);
    put_varint(out, value as u64);
}

fn bytes_fields<'a>(fields: &[Field<'a>], number: u32) -> impl Iterator<Item = &'a [u8]> {
    fields
        .iter()
        .filter(move |field| field.number == number)
        .filter_map(|field| match field.value {
            Value::Bytes(bytes) => Some(bytes),
            _ => None,
        })
}

fn string(fields: &[Field], number: u32) -> Result<String> {
    let bytes = bytes_fields(fields, number).next().unwrap_or_default();
    Ok(std::str::from_utf8(bytes)?.to_owned())
}

fn strings(fields: &[Field], number: u32) -> Result<Vec<String>> {
    bytes_fields(fields, number)
        .map(|bytes| Ok(std::str::from_utf8(bytes)?.to_owned()))
        .collect()
}

fn varint(fields: &[Field], number: u32) -> Option<u64> {
    fields
        .iter()
        .filter(|field| field.number == number)
        .find_map(|field| match field.value {
            Value::Varint(value) => Some(value),
            _ => None,
        })
}

fn ints(fields: &[Field], number: u32) -> Result<Vec<i64>> {
    let mut out = Vec::new();
    for field in fields.iter().filter(|field| field.number == number) {
        match field.value {
            Value::Varint(value) => out.push(value as i64),
            Value::Bytes(packed) => {
                let mut pos = 0;
                while pos < packed.len() {
                    out.push(read_varint(packed, &mut pos)? as i64);
                }
            }
            Value::Fixed => bail!("unexpected fixed-size integer"),
        }
    }
    Ok(out)
}

enum Attribute {
    Int(i64),
    Ints(Vec<i64>),
    String(Vec<u8>),
    Other,
}

fn int_attribute(name: &str, value: i64) -> Vec<u8> {
    let mut out = Vec::new();
    put_bytes(&mut out, ATTRIBUTE_NAME, name.as_bytes());
    put_int(&mut out, ATTRIBUTE_I, value);
    put_int(&mut out, ATTRIBUTE_TYPE, ATTRIBUTE_TYPE_INT);
    out
}

fn ints_attribute(name: &str, values: &[i64]) -> Vec<u8> {
    let mut out = Vec::new();
    put_bytes(&mut out, ATTRIBUTE_NAME, name.as_bytes());
    for &value in values {
        put_int(&mut out, ATTRIBUTE_INTS, value);
    }
    put_int(&mut out, ATTRIBUTE_TYPE, ATTRIBUTE_TYPE_INTS);
    out
}

fn string_attribute(name: &str, value: &str) -> Vec<u8> {
    let mut out = Vec::new();
    put_bytes(&mut out, ATTRIBUTE_NAME, name.as_bytes());
    put_bytes(&mut out, ATTRIBUTE_S, value.as_bytes());
    put_int(&mut out, ATTRIBUTE_TYPE, ATTRIBUTE_TYPE_STRING);
    out
}

struct Node {
    inputs: Vec<String>,
    outputs: Vec<String>,
    op_type: String,
    rest: Vec<u8>,
}

impl Node {
    fn parse(bytes: &[u8]) -> Result<Self> {
        let fields = fields(bytes)?;
        Ok(Self {
            inputs: strings(&fields, NODE_INPUT)?,
            outputs: strings(&fields, NODE_OUTPUT)?,
            op_type: string(&fields, NODE_OP_TYPE)?,
            rest: fields
                .iter()
                .filter(|field| field.number != NODE_INPUT && field.number != NODE_OUTPUT)
                .flat_map(|field| field.raw)
                .copied()
                .collect(),
        })
    }

    fn new(
        name: &str,
        op_type: &str,
        inputs: Vec<String>,
        outputs: Vec<String>,
        attributes: &[Vec<u8>],
    ) -> Self {
        let mut rest = Vec::new();
        put_bytes(&mut rest, NODE_NAME, name.as_bytes());
        put_bytes(&mut rest, NODE_OP_TYPE, op_type.as_bytes());
        for attribute in attributes {
            put_bytes(&mut rest, NODE_ATTRIBUTE, attribute);
        }
        Self {
            inputs,
            outputs,
            op_type: op_type.to_owned(),
            rest,
        }
    }

    fn name(&self) -> Result<String> {
        string(&fields(&self.rest)?, NODE_NAME)
    }

    fn attributes(&self) -> Result<HashMap<String, Attribute>> {
        let fields = fields(&self.rest)?;
        bytes_fields(&fields, NODE_ATTRIBUTE)
            .map(|bytes| {
                let attribute = self::fields(bytes)?;
                let name = string(&attribute, ATTRIBUTE_NAME)?;
                let value = match varint(&attribute, ATTRIBUTE_TYPE).map(|t| t as i64) {
                    Some(ATTRIBUTE_TYPE_INT) => {
                        Attribute::Int(varint(&attribute, ATTRIBUTE_I).unwrap_or(0) as i64)
                    }
                    Some(ATTRIBUTE_TYPE_INTS) => Attribute::Ints(ints(&attribute, ATTRIBUTE_INTS)?),
                    Some(ATTRIBUTE_TYPE_STRING) => Attribute::String(
                        bytes_fields(&attribute, ATTRIBUTE_S)
                            .next()
                            .unwrap_or_default()
                            .to_vec(),
                    ),
                    _ => Attribute::Other,
                };
                Ok((name, value))
            })
            .collect()
    }

    fn int(&self, name: &str) -> Result<Option<i64>> {
        Ok(match self.attributes()?.remove(name) {
            Some(Attribute::Int(value)) => Some(value),
            _ => None,
        })
    }

    fn ints(&self, name: &str) -> Result<Option<Vec<i64>>> {
        Ok(match self.attributes()?.remove(name) {
            Some(Attribute::Ints(values)) => Some(values),
            _ => None,
        })
    }

    fn has_subgraph(&self) -> Result<bool> {
        let fields = fields(&self.rest)?;
        for attribute in bytes_fields(&fields, NODE_ATTRIBUTE) {
            let kind = varint(&self::fields(attribute)?, ATTRIBUTE_TYPE).map(|t| t as i64);
            if matches!(kind, Some(ATTRIBUTE_TYPE_GRAPH | ATTRIBUTE_TYPE_GRAPHS)) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn encode(&self, out: &mut Vec<u8>) {
        let mut node = Vec::new();
        for input in &self.inputs {
            put_bytes(&mut node, NODE_INPUT, input.as_bytes());
        }
        for output in &self.outputs {
            put_bytes(&mut node, NODE_OUTPUT, output.as_bytes());
        }
        node.extend_from_slice(&self.rest);
        put_bytes(out, GRAPH_NODE, &node);
    }
}

struct Initializer<'a> {
    name: String,
    dims: Vec<i64>,
    data_type: u64,
    raw_data: Option<Cow<'a, [u8]>>,
    original: &'a [u8],
    other: Vec<u8>,
    changed: bool,
}

impl<'a> Initializer<'a> {
    fn parse(bytes: &'a [u8]) -> Result<Self> {
        let fields = fields(bytes)?;
        Ok(Self {
            name: string(&fields, TENSOR_NAME)?,
            dims: ints(&fields, TENSOR_DIMS)?,
            data_type: varint(&fields, TENSOR_DATA_TYPE).unwrap_or(0),
            raw_data: bytes_fields(&fields, TENSOR_RAW_DATA)
                .next()
                .map(Cow::Borrowed),
            original: bytes,
            other: fields
                .iter()
                .filter(|field| {
                    ![TENSOR_DIMS, TENSOR_DATA_TYPE, TENSOR_RAW_DATA].contains(&field.number)
                })
                .flat_map(|field| field.raw)
                .copied()
                .collect(),
            changed: false,
        })
    }

    fn floats(&self) -> Result<Vec<f32>> {
        ensure!(
            self.data_type == FLOAT,
            "initializer {} is not float32",
            self.name
        );
        let raw = self
            .raw_data
            .as_ref()
            .ok_or_else(|| anyhow!("initializer {} has no raw data", self.name))?;
        Ok(raw
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&bytes| f32::from_le_bytes(bytes))
            .collect())
    }

    fn set_floats(&mut self, dims: Vec<i64>, values: &[f32]) {
        self.dims = dims;
        self.raw_data = Some(
            values
                .iter()
                .flat_map(|value| value.to_le_bytes())
                .collect(),
        );
        self.changed = true;
    }

    fn convert_to_float(&mut self) -> Result<()> {
        let raw = self
            .raw_data
            .as_ref()
            .ok_or_else(|| anyhow!("initializer {} has no raw data", self.name))?;
        let values: Vec<f32> = raw
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&bytes| f16::from_le_bytes(bytes).to_f32())
            .collect();
        self.data_type = FLOAT;
        self.set_floats(self.dims.clone(), &values);
        Ok(())
    }

    fn convert_to_half(&mut self) -> Result<()> {
        let halves: Vec<u8> = self
            .floats()?
            .into_iter()
            .flat_map(|value| f16::from_f32(value).to_le_bytes())
            .collect();
        self.raw_data = Some(Cow::Owned(halves));
        self.data_type = FLOAT16;
        self.changed = true;
        Ok(())
    }

    fn set_dims(&mut self, dims: Vec<i64>) {
        self.dims = dims;
        self.changed = true;
    }

    fn encode(&self, out: &mut Vec<u8>) {
        if !self.changed {
            put_bytes(out, GRAPH_INITIALIZER, self.original);
            return;
        }
        let mut tensor = self.other.clone();
        for &dim in &self.dims {
            put_int(&mut tensor, TENSOR_DIMS, dim);
        }
        put_int(&mut tensor, TENSOR_DATA_TYPE, self.data_type as i64);
        if let Some(raw) = &self.raw_data {
            put_bytes(&mut tensor, TENSOR_RAW_DATA, raw);
        }
        put_bytes(out, GRAPH_INITIALIZER, &tensor);
    }
}

fn ints_or(attributes: &HashMap<String, Attribute>, name: &str, default: &[i64]) -> Vec<i64> {
    match attributes.get(name) {
        Some(Attribute::Ints(values)) => values.clone(),
        _ => default.to_vec(),
    }
}

fn conv_transpose_as_conv(
    node: &Node,
    initializers: &mut [Initializer],
    index: &HashMap<String, usize>,
    uses: &HashMap<&str, usize>,
    depth_to_space: bool,
) -> Result<Option<Vec<Node>>> {
    let attributes = node.attributes()?;
    let single_use = |name: &str| {
        index
            .get(name)
            .copied()
            .filter(|_| uses.get(name) == Some(&1))
    };
    let Some(weight) = node.inputs.get(1).and_then(|name| single_use(name)) else {
        return Ok(None);
    };
    let [c_in, c_out, kh, kw] = initializers[weight].dims[..] else {
        return Ok(None);
    };
    let (c_in, c_out, kh, kw) = (c_in as usize, c_out as usize, kh as usize, kw as usize);
    let plain = matches!(attributes.get("group"), None | Some(Attribute::Int(1)))
        && ints_or(&attributes, "dilations", &[1, 1]) == [1, 1]
        && ints_or(&attributes, "output_padding", &[0, 0]) == [0, 0]
        && !attributes.contains_key("output_shape")
        && match attributes.get("auto_pad") {
            None => true,
            Some(Attribute::String(mode)) => mode == b"NOTSET",
            Some(_) => false,
        };
    if !plain || initializers[weight].data_type != FLOAT {
        return Ok(None);
    }
    let strides = ints_or(&attributes, "strides", &[1, 1]);
    let pads = ints_or(&attributes, "pads", &[0, 0, 0, 0]);
    let w = initializers[weight].floats()?;
    let name = node.name()?;

    if strides == [1, 1] && pads.len() == 4 {
        let kernel = [kh as i64, kw as i64, kh as i64, kw as i64];
        if pads
            .iter()
            .zip(kernel)
            .any(|(&pad, k)| pad < 0 || pad > k - 1)
        {
            return Ok(None);
        }
        let mut flipped = vec![0.0f32; w.len()];
        for ci in 0..c_in {
            for co in 0..c_out {
                for y in 0..kh {
                    for x in 0..kw {
                        flipped[((co * c_in + ci) * kh + y) * kw + x] =
                            w[((ci * c_out + co) * kh + (kh - 1 - y)) * kw + (kw - 1 - x)];
                    }
                }
            }
        }
        let dims = vec![c_out as i64, c_in as i64, kh as i64, kw as i64];
        initializers[weight].set_floats(dims, &flipped);
        let conv_pads: Vec<i64> = pads
            .iter()
            .zip(kernel)
            .map(|(&pad, k)| k - 1 - pad)
            .collect();
        return Ok(Some(vec![Node::new(
            &name,
            "Conv",
            node.inputs.clone(),
            node.outputs.clone(),
            &[
                ints_attribute("kernel_shape", &[kh as i64, kw as i64]),
                ints_attribute("pads", &conv_pads),
                ints_attribute("strides", &[1, 1]),
            ],
        )]));
    }

    let block = kh;
    if !depth_to_space
        || kh != kw
        || strides != [kh as i64, kw as i64]
        || pads.iter().any(|&pad| pad != 0)
    {
        return Ok(None);
    }
    let bias = match node.inputs.get(2).filter(|name| !name.is_empty()) {
        Some(name) => match single_use(name) {
            Some(bias) if initializers[bias].data_type == FLOAT => Some(bias),
            _ => return Ok(None),
        },
        None => None,
    };
    let mut pointwise = vec![0.0f32; w.len()];
    for ci in 0..c_in {
        for co in 0..c_out {
            for y in 0..block {
                for x in 0..block {
                    pointwise[((co * block + y) * block + x) * c_in + ci] =
                        w[((ci * c_out + co) * block + y) * block + x];
                }
            }
        }
    }
    let channels = (c_out * block * block) as i64;
    initializers[weight].set_floats(vec![channels, c_in as i64, 1, 1], &pointwise);
    if let Some(bias) = bias {
        let repeated: Vec<f32> = initializers[bias]
            .floats()?
            .into_iter()
            .flat_map(|value| std::iter::repeat_n(value, block * block))
            .collect();
        initializers[bias].set_floats(vec![channels], &repeated);
    }
    let spread = format!("{}_before_depth_to_space", node.outputs[0]);
    Ok(Some(vec![
        Node::new(
            &name,
            "Conv",
            node.inputs.clone(),
            vec![spread.clone()],
            &[ints_attribute("kernel_shape", &[1, 1])],
        ),
        Node::new(
            &format!("{}_depth_to_space", name),
            "DepthToSpace",
            vec![spread],
            node.outputs.clone(),
            &[
                int_attribute("blocksize", block as i64),
                string_attribute("mode", "CRD"),
            ],
        ),
    ]))
}

fn cast(name: &str, input: String, output: String, to: u64) -> Node {
    Node::new(
        name,
        "Cast",
        vec![input],
        vec![output],
        &[int_attribute("to", to as i64)],
    )
}

fn float_graph_inputs(
    graph: &[Field],
    initializers: &HashMap<String, usize>,
) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for bytes in bytes_fields(graph, GRAPH_INPUT) {
        let value_info = fields(bytes)?;
        let name = string(&value_info, VALUE_INFO_NAME)?;
        let elem_type = bytes_fields(&value_info, VALUE_INFO_TYPE)
            .next()
            .map(fields)
            .transpose()?
            .and_then(|ty| bytes_fields(&ty, TYPE_TENSOR).next().map(fields))
            .transpose()?
            .and_then(|tensor| varint(&tensor, TENSOR_TYPE_ELEM_TYPE));
        if elem_type == Some(FLOAT) && !initializers.contains_key(&name) {
            out.push(name);
        }
    }
    Ok(out)
}

fn graph_outputs(graph: &[Field]) -> Result<Vec<String>> {
    bytes_fields(graph, GRAPH_OUTPUT)
        .map(|bytes| string(&fields(bytes)?, VALUE_INFO_NAME))
        .collect()
}

fn to_half_precision(
    nodes: Vec<Node>,
    initializers: &mut [Initializer],
    index: &HashMap<String, usize>,
    inputs: &[String],
    outputs: &[String],
    keep_float: &[&str],
) -> Result<Vec<Node>> {
    let mut float_values: HashSet<String> =
        keep_float.iter().map(|&name| name.to_owned()).collect();
    let mut cast_back: HashSet<String> = float_values.clone();
    let mut half_nodes = Vec::with_capacity(nodes.len());
    for node in &nodes {
        let half = !node.inputs.iter().any(|input| float_values.contains(input));
        if !half {
            float_values.extend(node.outputs.iter().cloned());
        } else {
            ensure!(
                node.op_type != "Constant",
                "Constant nodes are not supported in half precision"
            );
            cast_back.extend(
                node.outputs
                    .iter()
                    .filter(|output| outputs.contains(output))
                    .cloned(),
            );
        }
        half_nodes.push(half);
    }

    for initializer in initializers.iter_mut().filter(|i| i.data_type == FLOAT) {
        let consumers: HashSet<bool> = nodes
            .iter()
            .zip(&half_nodes)
            .filter(|(node, _)| node.inputs.contains(&initializer.name))
            .map(|(_, &half)| half)
            .collect();
        match (consumers.contains(&true), consumers.contains(&false)) {
            (true, false) => initializer.convert_to_half()?,
            (true, true) => bail!("{} is used in both precisions", initializer.name),
            _ => {}
        }
    }

    let half_name = |name: &str| format!("{}_half", name);
    let mut out: Vec<Node> = inputs
        .iter()
        .map(|input| {
            cast(
                &format!("{}_cast", input),
                input.clone(),
                half_name(input),
                FLOAT16,
            )
        })
        .collect();
    let mut produced = HashSet::new();
    for (mut node, half) in nodes.into_iter().zip(half_nodes) {
        let mut casts = Vec::new();
        if half {
            for input in &mut node.inputs {
                if inputs.contains(input) && !index.contains_key(input) {
                    *input = half_name(input);
                }
            }
            for output in &mut node.outputs {
                if cast_back.contains(output) {
                    casts.push(cast(
                        &format!("{}_cast", output),
                        half_name(output),
                        output.clone(),
                        FLOAT,
                    ));
                    produced.insert(output.clone());
                    *output = half_name(output);
                }
            }
        }
        out.push(node);
        out.extend(casts);
    }
    for name in keep_float {
        ensure!(
            produced.contains(*name),
            "{} is not produced in half precision",
            name
        );
    }
    Ok(out)
}

fn input(node: &Node, i: usize) -> &str {
    node.inputs.get(i).map_or("", String::as_str)
}

fn constant(name: &str, dims: &[i64], data_type: u64, raw: &[u8]) -> Node {
    let mut tensor = Vec::new();
    for &dim in dims {
        put_int(&mut tensor, TENSOR_DIMS, dim);
    }
    put_int(&mut tensor, TENSOR_DATA_TYPE, data_type as i64);
    put_bytes(&mut tensor, TENSOR_RAW_DATA, raw);
    let mut value = Vec::new();
    put_bytes(&mut value, ATTRIBUTE_NAME, b"value");
    put_bytes(&mut value, ATTRIBUTE_T, &tensor);
    put_int(&mut value, ATTRIBUTE_TYPE, ATTRIBUTE_TYPE_TENSOR);
    Node::new(
        name,
        "Constant",
        Vec::new(),
        vec![name.to_owned()],
        &[value],
    )
}

fn int64_constant(name: &str, values: &[i64]) -> Node {
    let raw: Vec<u8> = values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect();
    constant(name, &[values.len() as i64], INT64, &raw)
}

fn float_constant(name: &str, dims: &[i64], values: &[f32]) -> Node {
    let raw: Vec<u8> = values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect();
    constant(name, dims, FLOAT, &raw)
}

fn op(name: &str, op_type: &str, inputs: &[&str], attributes: &[Vec<u8>]) -> Node {
    let inputs = inputs.iter().map(|&input| input.to_owned()).collect();
    Node::new(name, op_type, inputs, vec![name.to_owned()], attributes)
}

struct Graph<'a> {
    nodes: &'a [Node],
    producers: HashMap<&'a str, usize>,
    uses: HashMap<&'a str, usize>,
    initializers: &'a [Initializer<'a>],
    index: &'a HashMap<String, usize>,
    ranks: &'a HashMap<String, usize>,
}

impl<'a> Graph<'a> {
    fn new(
        nodes: &'a [Node],
        initializers: &'a [Initializer<'a>],
        index: &'a HashMap<String, usize>,
        ranks: &'a HashMap<String, usize>,
    ) -> Self {
        let mut producers = HashMap::new();
        let mut uses = HashMap::new();
        for (i, node) in nodes.iter().enumerate() {
            for output in &node.outputs {
                producers.insert(output.as_str(), i);
            }
            for input in &node.inputs {
                *uses.entry(input.as_str()).or_default() += 1;
            }
        }
        Self {
            nodes,
            producers,
            uses,
            initializers,
            index,
            ranks,
        }
    }

    fn node(&self, name: &str, op_type: &str) -> Option<&'a Node> {
        let node = &self.nodes[*self.producers.get(name)?];
        (node.op_type == op_type).then_some(node)
    }

    fn producer(&self, node: &Node, i: usize, op_type: &str) -> Result<&'a Node> {
        let name = input(node, i);
        self.node(name, op_type)
            .ok_or_else(|| anyhow!("{} does not come from {}", name, op_type))
    }

    fn tensor(&self, name: &str) -> Result<Vec<Field<'a>>> {
        if let Some(&i) = self.index.get(name) {
            return fields(self.initializers[i].original);
        }
        let node = self
            .node(name, "Constant")
            .ok_or_else(|| anyhow!("{} is not a constant", name))?;
        for attribute in bytes_fields(&fields(&node.rest)?, NODE_ATTRIBUTE) {
            let attribute = fields(attribute)?;
            if string(&attribute, ATTRIBUTE_NAME)? == "value"
                && let Some(tensor) = bytes_fields(&attribute, ATTRIBUTE_T).next()
            {
                return fields(tensor);
            }
        }
        bail!("{} has no constant value", name)
    }

    fn dims(&self, name: &str) -> Result<(Vec<i64>, u64)> {
        let tensor = self.tensor(name)?;
        Ok((
            ints(&tensor, TENSOR_DIMS)?,
            varint(&tensor, TENSOR_DATA_TYPE).unwrap_or(0),
        ))
    }

    fn values(&self, name: &str) -> Result<Vec<i64>> {
        let tensor = self.tensor(name)?;
        ensure!(
            varint(&tensor, TENSOR_DATA_TYPE) == Some(INT64),
            "{} is not int64",
            name
        );
        Ok(match bytes_fields(&tensor, TENSOR_RAW_DATA).next() {
            Some(raw) => raw
                .as_chunks::<8>()
                .0
                .iter()
                .map(|&bytes| i64::from_le_bytes(bytes))
                .collect(),
            None => ints(&tensor, TENSOR_INT64_DATA)?,
        })
    }

    fn rank(&self, name: &str) -> Option<usize> {
        if let Some(&rank) = self.ranks.get(name) {
            return Some(rank);
        }
        let gather = self.node(name, "Gather")?;
        let scalar_index = self.dims(input(gather, 1)).ok()?.0.is_empty();
        let rank = self.rank(input(gather, 0))?;
        (scalar_index && rank > 0).then(|| rank - 1)
    }

    fn equal_split(&self, split: &Node, axis: i64, rank: usize) -> Result<i64> {
        let sizes = self.values(input(split, 1))?;
        ensure!(
            split.int("axis")?.unwrap_or(0).rem_euclid(rank as i64) == axis
                && sizes.len() == split.outputs.len()
                && sizes.iter().all(|&size| size == sizes[0] && size > 0),
            "{} does not split axis {} evenly",
            split.name()?,
            axis
        );
        Ok(sizes[0])
    }
}

/// A Concat of patches cut out of a 3-D tensor by a Split per row and column.
fn patches_as_transpose(graph: &Graph, concat: &Node) -> Result<Option<Vec<Node>>> {
    let mut pieces = Vec::with_capacity(concat.inputs.len());
    for piece in &concat.inputs {
        let Some(unsqueeze) = graph.node(piece, "Unsqueeze") else {
            return Ok(None);
        };
        let Some(row_split) = graph.node(input(unsqueeze, 0), "Split") else {
            return Ok(None);
        };
        pieces.push((unsqueeze, row_split));
    }
    if pieces.len() < 2 || concat.int("axis")? != Some(1) {
        return Ok(None);
    }

    let column_split = graph.producer(pieces[0].1, 0, "Split")?;
    let image = input(column_split, 0);
    ensure!(
        graph.rank(image) == Some(3),
        "{} is not a 3-D tensor",
        image
    );
    let width = graph.equal_split(column_split, 2, 3)?;
    let (columns, rows) = (column_split.outputs.len(), pieces[0].1.outputs.len());
    let height = graph.equal_split(pieces[0].1, 1, 3)?;
    let mut order = Vec::with_capacity(pieces.len());
    for (unsqueeze, row_split) in &pieces {
        let column = column_split
            .outputs
            .iter()
            .position(|output| output == input(row_split, 0));
        let row = row_split
            .outputs
            .iter()
            .position(|output| output == input(unsqueeze, 0));
        ensure!(
            graph.values(input(unsqueeze, 1))? == [0]
                && row_split.outputs.len() == rows
                && graph.equal_split(row_split, 1, 3)? == height,
            "{} is not a patch",
            unsqueeze.name()?
        );
        order.push(column.zip(row));
    }
    let column_major = (0..columns).flat_map(|column| (0..rows).map(move |row| (column, row)));
    let row_major = (0..rows).flat_map(|row| (0..columns).map(move |column| (column, row)));
    let perm = if order.iter().copied().eq(column_major.map(Some)) {
        [3, 1, 0, 2, 4]
    } else if order.iter().copied().eq(row_major.map(Some)) {
        [1, 3, 0, 2, 4]
    } else {
        bail!("patches are not in row or column order");
    };

    let name = |suffix: &str| format!("{}_{}", concat.outputs[0], suffix);
    let (grid_shape, grid, patches) = (name("grid_shape"), name("grid"), name("patches"));
    let patches_shape = name("patches_shape");
    let (rows, columns) = (rows as i64, columns as i64);
    let mut reshape = op(
        &name("reshape"),
        "Reshape",
        &[&patches, &patches_shape],
        &[],
    );
    reshape.outputs = concat.outputs.clone();
    Ok(Some(vec![
        int64_constant(&grid_shape, &[-1, rows, height, columns, width]),
        op(&grid, "Reshape", &[image, &grid_shape], &[]),
        op(
            &patches,
            "Transpose",
            &[&grid],
            &[ints_attribute("perm", &perm)],
        ),
        int64_constant(&patches_shape, &[1, -1, height, width]),
        reshape,
    ]))
}

/// The row (axis 0) or column (axis 1) index a deformable convolution gathers from: a Clip of the
/// floored sampling position, plus one for the far neighbour. Returns the Floor and whether it's
/// the far neighbour.
fn gather_index<'a>(
    graph: &Graph<'a>,
    index: &str,
    axis: i64,
    padded_size: i64,
) -> Result<(&'a Node, bool)> {
    let clip = graph
        .node(index, "Reshape")
        .and_then(|reshape| graph.node(input(reshape, 0), "Clip"))
        .ok_or_else(|| anyhow!("{} is not a clipped index", index))?;
    ensure!(
        graph.values(input(clip, 1))? == [0] && graph.values(input(clip, 2))? == [padded_size - 1],
        "{} clips to an unexpected range",
        clip.name()?
    );
    let (slice, far) = match graph.node(input(clip, 0), "Add") {
        Some(add) => {
            let (slice, one) = match graph.node(input(add, 0), "Slice") {
                Some(slice) => (slice, input(add, 1)),
                None => (graph.producer(add, 1, "Slice")?, input(add, 0)),
            };
            ensure!(
                graph.values(one)? == [1],
                "{} does not add one",
                add.name()?
            );
            (slice, true)
        }
        None => (graph.producer(clip, 0, "Slice")?, false),
    };
    ensure!(
        graph.values(input(slice, 1))? == [axis]
            && graph.values(input(slice, 2))? == [axis + 1]
            && graph.values(input(slice, 3))? == [3],
        "{} slices an unexpected coordinate",
        slice.name()?
    );
    let cast = graph.producer(slice, 0, "Cast")?;
    Ok((graph.producer(cast, 0, "Floor")?, far))
}

/// The stride-k Conv of an exported deformable convolution. GridSample's zero padding stands for
/// the zero border that the gathered indices are clipped into.
fn deformable_conv_as_grid_sample(
    graph: &Graph,
    conv: &Node,
    opset: i64,
    reshaped: &mut Vec<(usize, Vec<i64>)>,
) -> Result<Option<Vec<Node>>> {
    let Some(spread) = graph
        .node(input(conv, 0), "Reshape")
        .and_then(|reshape| graph.node(input(reshape, 0), "Transpose"))
    else {
        return Ok(None);
    };
    if spread.ints("perm")?.as_deref() != Some(&[0, 1, 4, 2, 5, 3]) {
        return Ok(None);
    }

    let kernel = conv.ints("kernel_shape")?.unwrap_or_default();
    let [kh, kw] = kernel[..] else {
        bail!("{} is not a 2-D convolution", conv.name()?);
    };
    let weight_name = input(conv, 1);
    let weight = graph
        .index
        .get(weight_name)
        .copied()
        .filter(|_| graph.uses.get(weight_name) == Some(&1));
    let weight_dims = weight.map(|weight| &graph.initializers[weight].dims[..]);
    let (Some(weight), Some(&[o, c, ..])) = (weight, weight_dims) else {
        bail!("{} has shared or computed weights", conv.name()?);
    };
    ensure!(
        conv.ints("strides")?.as_ref() == Some(&kernel)
            && conv.int("group")?.unwrap_or(1) == 1
            && conv.ints("dilations")?.is_none_or(|d| d == [1, 1])
            && conv.ints("pads")?.is_none_or(|p| p.iter().all(|&p| p == 0))
            && conv.inputs.len() == 2
            && weight_dims == Some(&[o, c, kh, kw])
            && graph.initializers[weight].data_type == FLOAT
            && opset >= 16,
        "{} is not a plain stride-k convolution",
        conv.name()?
    );
    let k = kh * kw;
    let taps = graph.producer(spread, 0, "Reshape")?;
    let [1, tc, tkh, tkw, h, w] = graph.values(input(taps, 1))?[..] else {
        bail!("{} has an unexpected shape", taps.name()?);
    };
    let layout = graph.producer(conv, 0, "Reshape")?;
    ensure!(
        [tc, tkh, tkw] == [c, kh, kw] && graph.values(input(layout, 1))? == [1, c, h * kh, w * kw],
        "{} has an unexpected shape",
        layout.name()?
    );
    let modulated = graph.producer(taps, 0, "Mul")?;
    let (sum, modulator) = match graph.node(input(modulated, 0), "Sum") {
        Some(sum) => (sum, graph.producer(modulated, 1, "Reshape")?),
        None => (
            graph.producer(modulated, 1, "Sum")?,
            graph.producer(modulated, 0, "Reshape")?,
        ),
    };
    ensure!(
        graph.values(input(modulator, 1))? == [1, 1, 1, k, h, w] && sum.inputs.len() == 4,
        "{} is not a modulated sum of four neighbours",
        modulated.name()?
    );

    let mut pad = None;
    let mut floor = None;
    let mut neighbours = Vec::with_capacity(4);
    for term in &sum.inputs {
        let term = graph
            .node(term, "Mul")
            .ok_or_else(|| anyhow!("{} is not a weighted sample", term))?;
        let gather = term
            .inputs
            .iter()
            .find_map(|factor| {
                let samples = graph.node(factor, "Reshape")?;
                let samples = graph.node(input(samples, 0), "Transpose")?;
                graph.node(input(samples, 0), "GatherND")
            })
            .ok_or_else(|| {
                anyhow!(
                    "{} does not gather samples",
                    term.name().unwrap_or_default()
                )
            })?;
        let image = graph.producer(gather, 0, "Transpose")?;
        let padded = graph.producer(image, 0, "Reshape")?;
        let [1, 1, pc, hp, wp] = graph.values(input(padded, 1))?[..] else {
            bail!("{} has an unexpected shape", padded.name()?);
        };
        let padding = graph.producer(padded, 0, "Pad")?;
        let indices = graph.producer(gather, 1, "Concat")?;
        ensure!(
            gather.int("batch_dims")? == Some(2)
                && image.ints("perm")?.as_deref() == Some(&[0, 1, 3, 4, 2])
                && pc == c
                && indices.inputs.len() == 2,
            "{} is not a neighbour lookup",
            gather.name()?
        );
        let (row_floor, far_row) = gather_index(graph, input(indices, 0), 0, hp)?;
        let (column_floor, far_column) = gather_index(graph, input(indices, 1), 1, wp)?;
        let (first, first_hp, first_wp) = *pad.get_or_insert((padding, hp, wp));
        let first_floor = *floor.get_or_insert(row_floor);
        ensure!(
            std::ptr::eq(first, padding)
                && (first_hp, first_wp) == (hp, wp)
                && std::ptr::eq(first_floor, row_floor)
                && std::ptr::eq(row_floor, column_floor),
            "{} samples another input or position",
            gather.name()?
        );
        neighbours.push((far_row, far_column));
    }
    neighbours.sort();
    ensure!(
        neighbours == [(false, false), (false, true), (true, false), (true, true)],
        "{} does not sum the four neighbours",
        sum.name()?
    );

    let (Some((padding, hp, wp)), Some(floor)) = (pad, floor) else {
        bail!("no neighbours");
    };
    let pads = graph.values(input(padding, 1))?;
    let p = pads.get(2).copied().unwrap_or(0);
    let (height, width) = (hp - 2 * p, wp - 2 * p);
    let zeros = match padding.attributes()?.remove("mode") {
        None => true,
        Some(Attribute::String(mode)) => mode == b"constant",
        Some(_) => false,
    };
    ensure!(
        zeros
            && padding.inputs.len() == 2
            && pads == [0, 0, p, p, 0, 0, p, p]
            && p >= 1
            && height > 1
            && width > 1,
        "{} is not a zero padding",
        padding.name()?
    );
    let positions = input(floor, 0);
    let offset = graph
        .node(positions, "Add")
        .ok_or_else(|| anyhow!("{} is not a sampling grid plus offsets", positions))?;
    ensure!(
        offset.inputs.iter().any(|name| graph
            .dims(name)
            .is_ok_and(|dims| dims == (vec![1, 1, k, 2, h, w], FLOAT))),
        "{} is not a sampling grid plus offsets",
        offset.name()?
    );

    // GridSample with align_corners maps -1 and 1 to the first and last pixel of the unpadded input.
    let (sy, sx) = (2.0 / (height - 1) as f64, 2.0 / (width - 1) as f64);
    let scale = [sy as f32, sx as f32];
    let shift = [
        (-(p as f64) * sy - 1.0) as f32,
        (-(p as f64) * sx - 1.0) as f32,
    ];
    let mode = if opset >= 20 { "linear" } else { "bilinear" };
    let n = |suffix: &str| format!("{}_{}", conv.outputs[0], suffix);
    let hw = h * w;
    let mut output = op(
        &n("output"),
        "Reshape",
        &[&n("product"), &n("output_shape")],
        &[],
    );
    output.outputs = conv.outputs.clone();
    let nodes = vec![
        int64_constant(&n("positions_shape"), &[k, 2, hw]),
        op(
            &n("positions"),
            "Reshape",
            &[positions, &n("positions_shape")],
            &[],
        ),
        float_constant(&n("scale"), &[1, 2, 1], &scale),
        op(&n("scaled"), "Mul", &[&n("positions"), &n("scale")], &[]),
        float_constant(&n("shift"), &[1, 2, 1], &shift),
        op(&n("normalized"), "Add", &[&n("scaled"), &n("shift")], &[]),
        int64_constant(&n("xy"), &[1, 0]),
        op(
            &n("swapped"),
            "Gather",
            &[&n("normalized"), &n("xy")],
            &[int_attribute("axis", 1)],
        ),
        op(
            &n("transposed"),
            "Transpose",
            &[&n("swapped")],
            &[ints_attribute("perm", &[0, 2, 1])],
        ),
        int64_constant(&n("grid_shape"), &[1, k, hw, 2]),
        op(
            &n("grid"),
            "Reshape",
            &[&n("transposed"), &n("grid_shape")],
            &[],
        ),
        op(
            &n("samples"),
            "GridSample",
            &[input(padding, 0), &n("grid")],
            &[
                string_attribute("mode", mode),
                string_attribute("padding_mode", "zeros"),
                int_attribute("align_corners", 1),
            ],
        ),
        int64_constant(&n("modulator_shape"), &[1, 1, k, hw]),
        op(
            &n("modulator"),
            "Reshape",
            &[input(modulator, 0), &n("modulator_shape")],
            &[],
        ),
        op(
            &n("modulated"),
            "Mul",
            &[&n("samples"), &n("modulator")],
            &[],
        ),
        int64_constant(&n("columns_shape"), &[1, c * k, hw]),
        op(
            &n("columns"),
            "Reshape",
            &[&n("modulated"), &n("columns_shape")],
            &[],
        ),
        op(&n("product"), "MatMul", &[weight_name, &n("columns")], &[]),
        int64_constant(&n("output_shape"), &[1, o, h, w]),
        output,
    ];
    reshaped.push((weight, vec![o, c * k]));
    Ok(Some(nodes))
}

fn remove_dead_nodes(nodes: &mut Vec<Node>, outputs: &[String]) -> Result<()> {
    for node in nodes.iter() {
        if node.has_subgraph()? {
            return Ok(());
        }
    }
    let mut keep = vec![false; nodes.len()];
    let mut live: HashSet<&str> = outputs.iter().map(String::as_str).collect();
    for (i, node) in nodes.iter().enumerate().rev() {
        if node
            .outputs
            .iter()
            .any(|output| live.contains(output.as_str()))
        {
            keep[i] = true;
            live.extend(node.inputs.iter().map(String::as_str));
        }
    }
    let mut keep = keep.into_iter();
    nodes.retain(|_| keep.next().unwrap_or(true));
    Ok(())
}

fn input_ranks(graph: &[Field]) -> Result<HashMap<String, usize>> {
    let mut ranks = HashMap::new();
    for value in bytes_fields(graph, GRAPH_INPUT) {
        let value = fields(value)?;
        let shape = bytes_fields(&value, VALUE_INFO_TYPE)
            .next()
            .map(fields)
            .transpose()?
            .and_then(|kind| bytes_fields(&kind, TYPE_TENSOR).next())
            .map(fields)
            .transpose()?
            .and_then(|tensor| bytes_fields(&tensor, TENSOR_TYPE_SHAPE).next());
        if let Some(shape) = shape {
            let rank = bytes_fields(&fields(shape)?, SHAPE_DIM).count();
            ranks.insert(string(&value, VALUE_INFO_NAME)?, rank);
        }
    }
    Ok(ranks)
}

fn float_cast(node: &Node) -> Result<Option<Node>> {
    if node.op_type != "Cast"
        || !matches!(node.attributes()?.get("to"), Some(Attribute::Int(to)) if *to == FLOAT16 as i64)
    {
        return Ok(None);
    }
    Ok(Some(Node::new(
        &node.name()?,
        "Cast",
        node.inputs.clone(),
        node.outputs.clone(),
        &[int_attribute("to", FLOAT as i64)],
    )))
}

fn int64_scalar(name: &str, value: i64) -> Vec<u8> {
    let mut tensor = Vec::new();
    put_int(&mut tensor, TENSOR_DATA_TYPE, INT64 as i64);
    put_bytes(&mut tensor, TENSOR_NAME, name.as_bytes());
    put_bytes(&mut tensor, TENSOR_RAW_DATA, &value.to_le_bytes());
    tensor
}

fn rewrite(
    model: &[u8],
    depth_to_space: bool,
    half_precision_except: Option<&[&str]>,
    full_precision: bool,
) -> Result<Option<(Vec<u8>, Vec<String>)>> {
    let model_fields = fields(model)?;
    let graph_bytes = bytes_fields(&model_fields, MODEL_GRAPH)
        .next()
        .ok_or_else(|| anyhow!("model has no graph"))?;
    let graph = fields(graph_bytes)?;

    let input_name = |field: &Field| match field.value {
        Value::Bytes(input) if field.number == GRAPH_INPUT => {
            fields(input).and_then(|input| string(&input, VALUE_INFO_NAME))
        }
        _ => Ok(String::new()),
    };
    let input_names = graph.iter().map(input_name).collect::<Result<Vec<_>>>()?;
    let constants: Vec<_> = CONSTANT_INPUTS
        .into_iter()
        .filter(|(name, _)| input_names.iter().any(|input| input == name))
        .collect();

    let parsed = bytes_fields(&graph, GRAPH_NODE)
        .map(Node::parse)
        .collect::<Result<Vec<_>>>()?;
    if half_precision_except.is_none()
        && !full_precision
        && constants.is_empty()
        && !parsed.iter().any(|node| {
            matches!(
                node.op_type.as_str(),
                "ConvTranspose" | "Split" | "GatherND"
            )
        })
    {
        return Ok(None);
    }
    let mut initializers = bytes_fields(&graph, GRAPH_INITIALIZER)
        .map(Initializer::parse)
        .collect::<Result<Vec<_>>>()?;
    let index: HashMap<String, usize> = initializers
        .iter()
        .enumerate()
        .map(|(i, initializer)| (initializer.name.clone(), i))
        .collect();

    let mut uses: HashMap<&str, usize> = HashMap::new();
    for input in parsed.iter().flat_map(|node| &node.inputs) {
        *uses.entry(input.as_str()).or_default() += 1;
    }
    let mut to_float = 0;
    if full_precision {
        ensure!(
            !parsed.iter().any(|node| node.op_type == "Constant"),
            "Constant nodes are not supported in full precision"
        );
        for initializer in initializers.iter_mut().filter(|i| i.data_type == FLOAT16) {
            initializer.convert_to_float()?;
            to_float += 1;
        }
    }
    let mut nodes = Vec::with_capacity(parsed.len());
    let mut converted = 0;
    for node in &parsed {
        if full_precision && let Some(cast) = float_cast(node)? {
            nodes.push(cast);
            to_float += 1;
            continue;
        }
        let replacement = if node.op_type == "ConvTranspose" {
            conv_transpose_as_conv(node, &mut initializers, &index, &uses, depth_to_space)?
        } else {
            None
        };
        match replacement {
            Some(replacement) => {
                converted += 1;
                nodes.extend(replacement);
            }
            None => nodes.push(Node {
                inputs: node.inputs.clone(),
                outputs: node.outputs.clone(),
                op_type: node.op_type.clone(),
                rest: node.rest.clone(),
            }),
        }
    }

    let opset = bytes_fields(&model_fields, MODEL_OPSET_IMPORT)
        .map(fields)
        .collect::<Result<Vec<_>>>()?
        .iter()
        .filter(|opset| string(opset, OPSET_DOMAIN).is_ok_and(|domain| domain.is_empty()))
        .find_map(|opset| varint(opset, OPSET_VERSION))
        .unwrap_or(0) as i64;
    let ranks = input_ranks(&graph)?;
    let mut replacements = HashMap::new();
    let mut reshaped = Vec::new();
    let (mut patches, mut deformable) = (0, 0);
    {
        let graph = Graph::new(&nodes, &initializers, &index, &ranks);
        for (i, node) in nodes.iter().enumerate() {
            let replacement = match node.op_type.as_str() {
                "Concat" => patches_as_transpose(&graph, node),
                "Conv" => deformable_conv_as_grid_sample(&graph, node, opset, &mut reshaped),
                _ => continue,
            };
            match replacement {
                Ok(Some(replacement)) => {
                    if node.op_type == "Concat" {
                        patches += 1;
                    } else {
                        deformable += 1;
                    }
                    replacements.insert(i, replacement);
                }
                Ok(None) => {}
                Err(e) => log::warn!("Left {} as it is: {}", node.op_type, e),
            }
        }
    }
    for (weight, dims) in reshaped {
        initializers[weight].set_dims(dims);
    }
    if !replacements.is_empty() {
        nodes = nodes
            .into_iter()
            .enumerate()
            .flat_map(|(i, node)| replacements.remove(&i).unwrap_or_else(|| vec![node]))
            .collect();
        remove_dead_nodes(&mut nodes, &graph_outputs(&graph)?)?;
    }

    let changes: Vec<String> = [
        (converted, "ConvTranspose layers as Conv"),
        (patches, "patch splits as Reshape and Transpose"),
        (deformable, "deformable convolutions as GridSample"),
        (
            to_float,
            "half precision weights and casts in full precision",
        ),
    ]
    .into_iter()
    .filter(|&(count, _)| count > 0)
    .map(|(count, what)| format!("{} {}", count, what))
    .chain(
        constants
            .iter()
            .map(|(name, _)| format!("input {} as a constant", name)),
    )
    .collect();

    if let Some(keep_float) = half_precision_except {
        let inputs = float_graph_inputs(&graph, &index)?;
        let outputs = graph_outputs(&graph)?;
        nodes = to_half_precision(
            nodes,
            &mut initializers,
            &index,
            &inputs,
            &outputs,
            keep_float,
        )?;
    }
    if changes.is_empty() && half_precision_except.is_none() {
        return Ok(None);
    }

    let mut new_graph = Vec::with_capacity(graph_bytes.len());
    let mut nodes_written = false;
    let mut initializers_written = false;
    for (field, input_name) in graph.iter().zip(&input_names) {
        match field.number {
            GRAPH_NODE if !nodes_written => {
                nodes.iter().for_each(|node| node.encode(&mut new_graph));
                nodes_written = true;
            }
            GRAPH_INITIALIZER if !initializers_written => {
                initializers
                    .iter()
                    .for_each(|initializer| initializer.encode(&mut new_graph));
                initializers_written = true;
            }
            GRAPH_NODE | GRAPH_INITIALIZER => {}
            GRAPH_VALUE_INFO if half_precision_except.is_some() || to_float > 0 => {}
            GRAPH_INPUT if constants.iter().any(|(name, _)| name == input_name) => {}
            _ => new_graph.extend_from_slice(field.raw),
        }
    }
    for &(name, value) in &constants {
        put_bytes(
            &mut new_graph,
            GRAPH_INITIALIZER,
            &int64_scalar(name, value),
        );
    }

    let mut out = Vec::with_capacity(model.len());
    for field in &model_fields {
        if field.number == MODEL_GRAPH {
            put_bytes(&mut out, MODEL_GRAPH, &new_graph);
        } else {
            out.extend_from_slice(field.raw);
        }
    }
    Ok(Some((out, changes)))
}

/// Whether models are rewritten for sessions on the GPU (WebGPU on Linux) or on the CPU (x86-64).
pub fn rewrites_models(use_gpu: bool) -> bool {
    (use_gpu && cfg!(target_os = "linux")) || (!use_gpu && cfg!(target_arch = "x86_64"))
}

/// The precision a model runs in. Both conversions are only made for WebGPU.
#[derive(Clone, Copy)]
pub enum Precision<'a> {
    /// As the model file has it.
    Model,
    /// Float weights in 16 bits, except the listed values, which are cast back to 32 bits.
    Half(&'a [&'a str]),
    /// A half precision model's weights and casts in 32 bits.
    Full,
}

pub fn optimized_model(model_path: &Path, use_gpu: bool, precision: Precision) -> Option<Vec<u8>> {
    if !rewrites_models(use_gpu) {
        return None;
    }
    let depth_to_space = use_gpu;
    let (half_precision_except, full_precision) = match precision {
        Precision::Half(except) if depth_to_space => (Some(except), false),
        Precision::Full if depth_to_space => (None, true),
        _ => (None, false),
    };
    match fs::read(model_path)
        .map_err(anyhow::Error::from)
        .and_then(|model| {
            rewrite(
                &model,
                depth_to_space,
                half_precision_except,
                full_precision,
            )
        }) {
        Ok(Some((model, changes))) => {
            log::info!(
                "Rewrote {} in {}{}",
                changes.join(", "),
                model_path.display(),
                if half_precision_except.is_some() {
                    ", in half precision"
                } else {
                    ""
                }
            );
            Some(model)
        }
        Ok(None) => None,
        Err(e) => {
            log::warn!(
                "Could not optimize {}, using it as it is: {}",
                model_path.display(),
                e
            );
            None
        }
    }
}

fn graph_fields<'a>(model_fields: &[Field<'a>]) -> Result<Vec<Field<'a>>> {
    fields(
        bytes_fields(model_fields, MODEL_GRAPH)
            .next()
            .ok_or_else(|| anyhow!("model has no graph"))?,
    )
}

/// Returns the part of a model that computes `outputs`, with only the nodes, weights and inputs
/// they need, so a model with two independent branches can run one of them on its own.
pub fn extract_model(model: &[u8], outputs: &[&str]) -> Result<Vec<u8>> {
    let model_fields = fields(model)?;
    let graph = graph_fields(&model_fields)?;
    let nodes = bytes_fields(&graph, GRAPH_NODE)
        .map(Node::parse)
        .collect::<Result<Vec<_>>>()?;
    let producers: HashMap<&str, usize> = nodes
        .iter()
        .enumerate()
        .flat_map(|(i, node)| node.outputs.iter().map(move |output| (output.as_str(), i)))
        .collect();

    let mut needed: HashSet<&str> = outputs.iter().copied().collect();
    let mut pending = outputs.to_vec();
    let mut keep = vec![false; nodes.len()];
    while let Some(name) = pending.pop() {
        let &i = producers
            .get(name)
            .ok_or_else(|| anyhow!("{} is not computed by the model", name))?;
        if !keep[i] {
            keep[i] = true;
            for input in nodes[i].inputs.iter().filter(|input| !input.is_empty()) {
                if needed.insert(input.as_str()) && producers.contains_key(input.as_str()) {
                    pending.push(input);
                }
            }
        }
    }

    let mut new_graph = Vec::new();
    let mut node_index = 0;
    for field in &graph {
        let name = |number| match field.value {
            Value::Bytes(bytes) => string(&fields(bytes)?, number),
            _ => Ok(String::new()),
        };
        let kept = match field.number {
            GRAPH_NODE => {
                node_index += 1;
                keep[node_index - 1]
            }
            GRAPH_INITIALIZER => needed.contains(name(TENSOR_NAME)?.as_str()),
            GRAPH_INPUT | GRAPH_VALUE_INFO => needed.contains(name(VALUE_INFO_NAME)?.as_str()),
            GRAPH_OUTPUT => outputs.contains(&name(VALUE_INFO_NAME)?.as_str()),
            _ => true,
        };
        if kept {
            new_graph.extend_from_slice(field.raw);
        }
    }

    let mut out = Vec::with_capacity(new_graph.len() + 1024);
    for field in &model_fields {
        if field.number == MODEL_GRAPH {
            put_bytes(&mut out, MODEL_GRAPH, &new_graph);
        } else {
            out.extend_from_slice(field.raw);
        }
    }
    Ok(out)
}

pub fn float_initializer(model: &[u8], name: &str) -> Result<Vec<f32>> {
    let graph = graph_fields(&fields(model)?)?;
    for bytes in bytes_fields(&graph, GRAPH_INITIALIZER) {
        if string(&fields(bytes)?, TENSOR_NAME)? == name {
            return Initializer::parse(bytes)?.floats();
        }
    }
    bail!("model has no initializer {}", name)
}
