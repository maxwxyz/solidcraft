//! A kept measurement (`measurements`, see `kept-measurements.rs`) can be of the edges of one
//! closed flat loop: the value `perimeter`, and `area` with 2 to 64 edges as its items instead of
//! one face. Nothing else about it is saved differently. Older designs have none and need no step.
//! The last release warns about the newer format number, opens what it can read and keeps the list
//! when it saves.
