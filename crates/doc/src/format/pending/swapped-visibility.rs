//! Swap Shown and Hidden: the design's `visibility.swapped` is `true` while what shows is what was
//! hidden, so the opened design says so and the next swap goes back to the normal view. Older
//! designs have no such mark: one saved while swapped opens as a normal view, as before. The last
//! release opens a design with the mark with a warning about the newer format, shows and hides the
//! same items, and puts the mark back when it saves (`crates/doc/src/newer_file.rs`), also after a
//! swap back there. Where it has shown all that was hidden, by Show All or item by item, it has no
//! `visibility` left to save: it names that as not kept, and the design opens as a normal view.
