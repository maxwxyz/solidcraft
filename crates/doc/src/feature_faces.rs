//! The faces of a body that a feature made, for what is given to the feature and shows on them: its
//! identification colour and its appearance. Both read this one mapping, so they always agree.

use crate::ModelBody;
use crate::persistent_name::{FaceName, Suffix, made_by};

/// The faces of one body that take a value from the feature that made them.
#[derive(Clone, Debug, PartialEq)]
pub struct FeatureFaces<T> {
    /// (B-rep face index, value), in face order.
    pub faces: Vec<(usize, T)>,
    /// Faces that may be the feature's too, but that the history does not tell for certain: one
    /// without a verified name, or one merged from faces of several features. They take nothing.
    pub unsure: Vec<(usize, T)>,
}

impl<T> Default for FeatureFaces<T> {
    fn default() -> Self {
        Self { faces: Vec::new(), unsure: Vec::new() }
    }
}

/// Follow the exact maker of each B-rep face through trims and splits. A pattern or
/// mirror can give its copies a value of its own, otherwise they keep their source's.
pub fn feature_faces<T: PartialEq>(body: &ModelBody, value: impl Fn(u64) -> Option<T>) -> FeatureFaces<T> {
    let mut out = FeatureFaces::default();
    if body.body.is_mesh() {
        return out;
    }
    let of = |name: &str| {
        if name.contains("@F")
            && let Ok(parsed) = FaceName::parse(name)
        {
            // Walk from the outermost copy back to its seed. A split's
            // neighbouring faces are not part of this chain.
            for suffix in parsed.suffixes.iter().rev() {
                if let Suffix::Copy { feature, .. } = suffix
                    && let Some(own) = value(feature.0)
                {
                    return Some(own);
                }
            }
        }
        value(made_by(name)?)
    };
    let names = crate::naming::names(body);
    for (index, name) in names.faces.iter().enumerate() {
        let own = of(name);
        // A merged face may span several machining steps. Never apply one
        // step's value across another step's unmarked or differently marked area.
        let mut merged = names.info.get(index).into_iter().flat_map(|info| &info.aliases).map(|alias| of(alias));
        match merged.find(|alias| *alias != own) {
            None => {
                let Some(own) = own else { continue };
                if names.verified(index) && names.info.get(index).is_some() { out.faces.push((index, own)) } else { out.unsure.push((index, own)) }
            }
            Some(other) => out.unsure.extend(own.or(other).map(|value| (index, value))),
        }
    }
    out
}
