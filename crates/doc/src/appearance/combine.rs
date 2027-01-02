//! A body repainted after Combine still has its own entry in appearances.bodies.
//! Keep the exact faces it supplied, not a second copy of the finish on each result.
//! A new Combine does not opt in simply because its inputs already have a colour.

use super::{BTreeMap, BTreeSet, Document, FaceColorSlots, Look};
use crate::{FeatureKind, Model, ModelBody, naming};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Hash, Serialize, Deserialize)]
pub(crate) struct ToolFaces {
    combine: u64,
    names: BTreeSet<String>,
}

/// Look up tool faces once, not once per tool per result face. A name
/// claimed by two tools cannot safely carry either finish.
struct Origins<'a, T>(BTreeMap<&'a str, Option<T>>);

impl<'a, T: Copy> Origins<'a, T> {
    fn add(&mut self, source: &'a ToolFaces, look: T) {
        for name in &source.names {
            self.0.entry(name).and_modify(|slot| *slot = None).or_insert(Some(look));
        }
    }

    // An exact instance wins over its seed. A tool can itself be one patterned
    // instance or part of a previously split face.
    fn finish(&self, mut name: &str) -> Option<T> {
        for _ in 0..64 {
            if let Some(found) = self.0.get(name) {
                return *found;
            }
            if let Some(parent) = naming::parent_piece(name) {
                name = parent;
            } else {
                let (base, suffix) = naming::split_instance(name);
                if suffix.is_empty() {
                    break;
                }
                name = base;
            }
        }
        None
    }
}

/// Names collected before the command takes its undo snapshot.
pub struct ToolRepaint(BTreeMap<String, ToolFaces>);

impl ToolRepaint {
    pub fn apply(self, doc: &mut Document, bodies: &[String], clear: bool) {
        if clear {
            for name in bodies {
                doc.appearances.tools.remove(name);
            }
        } else {
            doc.appearances.tools.extend(self.0);
        }
    }
}

impl Document {
    /// An assignment made at the end of the history or with the marker before
    /// Combine. Validate all the missing bodies before changing the document.
    pub fn tool_repaint(&self, model: &Model, bodies: &[String], clear: bool) -> crate::Result<ToolRepaint> {
        let state = model.state();
        if bodies.is_empty() || (self.marker.is_none() && bodies.iter().all(|b| state.body(b).is_some())) {
            return Ok(ToolRepaint(BTreeMap::new()));
        }
        let wanted: BTreeSet<_> = bodies.iter().map(String::as_str).collect();
        let edits = self.collect_tools(model, Some(&wanted), clear)?;
        if wanted.iter().any(|name| state.body(name).is_none() && !edits.contains_key(*name)) {
            return Err(crate::DocError::Invalid("`bodies` must list existing bodies".into()));
        }
        Ok(ToolRepaint(edits))
    }

    // With no selection, enumerate only tools already consumed at the current marker.
    fn collect_tools(&self, model: &Model, wanted: Option<&BTreeSet<&str>>, clear: bool) -> crate::Result<BTreeMap<String, ToolFaces>> {
        let state = model.state();
        let end = self.marker.unwrap_or(self.features.len());
        let mut edits = BTreeMap::new();
        let retained = self
            .appearances
            .tools
            .iter()
            .filter(|(name, _)| wanted.is_some_and(|set| !set.contains(name.as_str())))
            .fold(0usize, |n, (_, link)| n.saturating_add(link.names.len()));
        let mut budget = 100_000usize.saturating_sub(retained);
        for (index, f) in self.features.iter().enumerate() {
            let FeatureKind::Combine { tools, tool_features, keep_tools: false, .. } = &f.kind else { continue };
            if f.suppressed || (wanted.is_none() && index >= end) {
                continue;
            }
            let rolled_back = index >= end;
            let candidates: BTreeSet<_> = tools
                .iter()
                .map(|t| t.0.as_str())
                .chain(tool_features.iter().filter_map(|id| self.feature(id.0)).flat_map(|maker| maker.body_names.iter().map(String::as_str)))
                .filter(|name| wanted.is_none_or(|set| set.contains(*name)) && state.body(name).is_some() == rolled_back)
                .collect();
            if candidates.is_empty() {
                continue;
            }
            let (before, after) = if rolled_back {
                (state.clone(), None)
            } else {
                let Some(result) = model.result(f.id).filter(|r| !r.skipped && r.error.is_none()) else { continue };
                (model.state_before(f.id), Some(&result.state))
            };
            for name in candidates {
                let Some(source) = before.body(name).filter(|b| !b.body.is_mesh()) else { continue };
                if after.is_some_and(|st| st.body(name).is_some()) {
                    continue;
                }
                if edits.contains_key(name) {
                    return Err(crate::DocError::Invalid(format!("more than one Combine uses up body `{name}`")));
                }
                let mut names = BTreeSet::new();
                if !clear {
                    let faces = naming::names(source);
                    budget =
                        budget.checked_sub(faces.faces.len()).ok_or_else(|| crate::DocError::Invalid("too many tool faces to repaint".into()))?;
                    for (i, face) in faces.faces.iter().enumerate() {
                        if faces.verified(i) && !face.is_empty() && faces.info.get(i).is_some_and(|info| info.aliases.is_empty()) {
                            names.insert(face.clone());
                        }
                    }
                    if names.is_empty() {
                        continue;
                    }
                }
                edits.insert(name.to_owned(), ToolFaces { combine: f.id, names });
            }
        }
        Ok(edits)
    }

    /// The Appearance dialog only offers consumed bodies with surviving, uniquely
    /// attributable faces. Use the same names as the paint path, even on copies
    /// of copies. A face with its own override won't change on application.
    pub fn combine_tool_faces(&self, model: &Model) -> BTreeMap<String, Vec<(String, usize)>> {
        let mut out: BTreeMap<String, Vec<(String, usize)>> = BTreeMap::new();
        let Ok(tools) = self.collect_tools(model, None, false) else { return out };
        if tools.is_empty() {
            return out;
        }
        let mut by_target = BTreeMap::new();
        for (name, source) in &tools {
            if let Some(FeatureKind::Combine { target, .. }) = self.feature(source.combine).map(|f| &f.kind) {
                by_target.entry(target.0.as_str()).or_insert_with(|| Origins(BTreeMap::new())).add(source, name);
            }
        }
        let overrides = self.face_overrides_by_body();
        for body in model.state().bodies.iter().filter(|b| !b.body.is_mesh()) {
            let targets: Vec<_> = self.combine_finish_targets(body.definition_name()).filter_map(|n| by_target.get(n)).collect();
            if targets.is_empty() {
                continue;
            }
            let mut painted = Vec::new();
            if let Some(list) = overrides.get(body.definition_name()) {
                self.apply_face_overrides_from(body, list.iter().copied(), &mut painted);
            }
            let fixed: BTreeSet<_> = painted.into_iter().map(|(i, _)| i).collect();
            let faces = naming::names(body);
            for (i, face) in faces.faces.iter().enumerate() {
                if fixed.contains(&i) || !faces.verified(i) || faces.info.get(i).is_some_and(|info| !info.aliases.is_empty()) {
                    continue;
                }
                let mut matches = targets.iter().filter_map(|origins| origins.finish(face));
                if let Some(name) = matches.next()
                    && matches.next().is_none()
                {
                    out.entry(name.clone()).or_default().push((body.name.clone(), i));
                }
            }
        }
        out
    }

    fn repainted_tools(&self) -> impl Iterator<Item = (&str, &ToolFaces, &Look)> {
        self.appearances.tools.iter().filter_map(|(tool, link)| {
            let look = self.appearances.bodies.get(tool)?;
            let index = self.feature_index(link.combine)?;
            let f = self.features.get(index)?;
            let FeatureKind::Combine { target, tools, tool_features, keep_tools: false, .. } = &f.kind else { return None };
            if f.suppressed || self.marker.is_some_and(|end| index >= end) {
                return None;
            }
            let uses_tool =
                tools.iter().any(|t| &t.0 == tool) || tool_features.iter().any(|id| self.feature(id.0).is_some_and(|g| g.body_names.contains(tool)));
            uses_tool.then_some((target.0.as_str(), link, look))
        })
    }

    /// The viewport computes this once when the document changes. The tool's
    /// finish can change without changing the geometry or the plate's finish.
    pub fn combine_finish_keys(&self) -> BTreeMap<String, u64> {
        use std::hash::{Hash, Hasher};
        let mut keys = BTreeMap::new();
        for (target, link, look) in self.repainted_tools() {
            let mut h = std::collections::hash_map::DefaultHasher::new();
            keys.get(target).hash(&mut h);
            link.hash(&mut h);
            serde_json::to_string(look).ok().hash(&mut h);
            keys.insert(target.to_owned(), h.finish());
        }
        keys
    }

    /// Include nested copies, but never a sibling body made by the same step.
    pub fn combine_finish_targets<'a>(&'a self, body: &'a str) -> impl Iterator<Item = &'a str> {
        std::iter::successors(Some(body), |name| self.copy_seed_body(name)).take(64)
    }

    pub(super) fn apply_tool_finishes(&self, b: &ModelBody, out: &mut Vec<(usize, Look)>) {
        if self.appearances.tools.is_empty() || b.body.is_mesh() {
            return;
        }
        let targets: BTreeSet<_> = self.combine_finish_targets(b.definition_name()).collect();
        let mut sources = Origins(BTreeMap::new());
        for (target, link, look) in self.repainted_tools() {
            if targets.contains(target) {
                sources.add(link, look);
            }
        }
        if sources.0.is_empty() {
            return;
        }
        let faces = naming::names(b);
        let mut slots = FaceColorSlots::from_initial(std::mem::take(out));
        for (i, name) in faces.faces.iter().enumerate() {
            if !faces.verified(i) || faces.info.get(i).is_some_and(|info| !info.aliases.is_empty()) {
                continue;
            }
            if let Some(look) = sources.finish(name) {
                slots.set(i, look.clone());
            }
        }
        *out = slots.into_vec();
    }
}
