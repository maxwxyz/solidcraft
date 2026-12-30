//! Contract and reply types for `linkage.targets` in `cmd/linkage_targets.rs` (#44942): sizes of a
//! four-bar that bring a point of its coupler to given points. Whether the joints make a four-bar,
//! whether a parameter exists and whether a point is on the coupler stay the handler's to check.

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::component::OccurrenceRef;
use super::motion_trace::{TraceMotionParams, occurrence_schema, point_schema, some_occurrence, some_point};
use super::types::IdOrName;

/// The most targets and sizes one call takes.
pub const MAX_TARGETS: usize = 64;
pub const MAX_SIZES: usize = 6;

/// Find sizes of a four-bar linkage that bring a point of its coupler to some target points. The
/// design is not changed: `parameters.change` with a candidate's `changes` takes it.
#[derive(Debug, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct TargetsParams {
    /// A kept motion trace, by its sketch's id or name: its point and its motion. Give this, or
    /// `occurrence` (the coupler), `point` and a motion of one joint.
    #[serde(default)]
    pub trace: Option<IdOrName>,
    #[serde(default, deserialize_with = "some_occurrence", skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "occurrence_schema")]
    pub occurrence: Option<Value>,
    #[serde(default, deserialize_with = "some_point", skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "point_schema")]
    pub point: Option<Value>,
    #[serde(flatten)]
    pub motion: TraceMotionParams,
    /// The points to come to, in the order they are to be passed.
    #[schemars(length(min = 1, max = MAX_TARGETS))]
    pub targets: Vec<TargetPoint>,
    /// The occurrence whose coordinates the targets' points are in: a part that stands still.
    /// Default: the design's.
    #[serde(default)]
    pub frame: Option<OccurrenceRef>,
    /// The sizes to vary; every other stays as it is.
    #[schemars(length(min = 1, max = MAX_SIZES))]
    pub vary: Vec<VariedSize>,
    /// The least transmission angle, in degrees, the motion must keep. Default: any.
    #[serde(default)]
    pub transmission: Option<f64>,
    /// How near (mm) the point must come to every target to count as a fit. Default: 0.01.
    #[serde(default)]
    pub tolerance: Option<f64>,
}

/// A target: `[x, y, z]`, or one with the input it is to be met at.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum TargetPoint {
    Place([f64; 3]),
    Keys(TargetKeys),
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TargetKeys {
    /// `[x, y, z]`, or with `sketch` a point's id there.
    #[schemars(schema_with = "target_point_schema")]
    pub point: Value,
    #[serde(default)]
    pub sketch: Option<IdOrName>,
    /// The driven joint's value there, in degrees. Default: any after the target before.
    #[serde(default)]
    pub at: Option<f64>,
}

/// A size to vary: a length parameter, or several that stay equal.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VariedSize {
    #[schemars(schema_with = "parameter_schema")]
    pub parameter: OneOrMore,
    /// The range it may take, in mm.
    pub min: f64,
    pub max: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum OneOrMore {
    One(String),
    More(Vec<String>),
}

fn parameter_schema(_: &mut SchemaGenerator) -> Schema {
    json_schema!({
        "description": "A length parameter's name, or a list of names that all take one value (two arms of a parallelogram).",
        "anyOf": [{"type": "string"}, {"type": "array", "items": {"type": "string"}, "minItems": 1, "maxItems": 16}],
    })
}

fn target_point_schema(_: &mut SchemaGenerator) -> Schema {
    json_schema!({
        "description": "[x, y, z] in mm, or with `sketch` the id of a point of that sketch.",
        "anyOf": [{"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3}, {"type": "string"}],
    })
}

/// What `linkage.targets` returns.
#[derive(Debug, Serialize, JsonSchema)]
pub struct TargetsResult {
    /// "fits": the first candidate meets every target within the tolerance and its motion was
    /// verified all the way. "nearest": no such sizes were found in the ranges; the first
    /// candidate came nearest, or its motion has a problem. "none": no sizes in the ranges carry
    /// the motion through every target.
    pub status: String,
    pub tolerance_mm: f64,
    /// The design as it is, judged the same way.
    pub now: Candidate,
    /// The best first.
    pub candidates: Vec<Candidate>,
    pub search: SearchReport,
    /// The four joints of the loop, from the driven one on.
    pub joints: [String; 4],
    /// What the search does not tell.
    pub note: String,
    /// In the warn parameter-check mode: what the call's parameters got wrong.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub param_warnings: Vec<String>,
}

/// How the search went.
#[derive(Debug, Serialize, JsonSchema)]
pub struct SearchReport {
    /// Sets of sizes looked at, and those that carry the motion through every target.
    pub tried: usize,
    pub running: usize,
    /// Whether it looked at the whole ranges; stopped before, better sizes may be left.
    pub whole: bool,
    /// With none that runs: the first target (from 0) that none comes to.
    pub blocked_at: Option<usize>,
}

/// Sizes, and what the linkage does with them, played on a copy of the design.
#[derive(Debug, Serialize, JsonSchema)]
pub struct Candidate {
    /// What `parameters.change` takes as `changes`; empty for the design as it is.
    pub changes: serde_json::Map<String, Value>,
    /// The value of each varied size, in mm.
    pub sizes_mm: Vec<f64>,
    pub targets: Vec<MetTarget>,
    /// The largest of the targets' errors; `null` when the motion ends before the last.
    pub worst_mm: Option<f64>,
    /// The least transmission angle on the way, in degrees.
    pub least_transmission_deg: Option<f64>,
    /// The motion between the targets, from the start on.
    pub stretches: Vec<Stretch>,
    /// The first stretch that is not "verified", or `null`.
    pub problem: Option<MotionProblem>,
    /// The point's path, world positions in mm.
    pub path: Vec<[f64; 3]>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct MetTarget {
    /// The driven joint's value, in degrees, and where the point is then; `null` when the motion
    /// does not come there.
    pub input: f64,
    pub at: Option<[f64; 3]>,
    pub error_mm: Option<f64>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Stretch {
    /// The driven joint's values, in degrees, it runs between.
    pub from: f64,
    pub to: f64,
    /// "verified": the loop closes, stays on its branch and keeps the limits at every value
    /// between. "problem": it does not. "open": it could not be told. "not_reached": the motion
    /// ends before.
    pub state: String,
}

/// Where the motion first has a problem, or cannot be verified.
#[derive(Debug, Serialize, JsonSchema)]
pub struct MotionProblem {
    /// "loop": the loop opens. "transmission": the transmission angle is less than asked for.
    /// "limit": a joint is at its limit. "dead_point": the members are in line and the linkage can
    /// go on either way. "branch": the design went on the other way than from the start.
    /// "contact": two parts of a contact set touch. "sizes": the design does not follow the varied
    /// sizes evenly, so between the played values nothing is known.
    pub why: String,
    /// The driven joint's value there, in degrees.
    pub input: f64,
    /// The joint at its limit.
    pub joint: Option<String>,
    /// Every joint's value there, as the copy of the design stands.
    pub pose: Vec<super::linkage::PoseValue>,
}
