//! A link keeps the patterns of features its design has (`patterns` of a design's link: name, holes and the
//! places of their copies), and a pattern of components that follows one of them names it beside the feature
//! that holds the linked bodies (`linked` of the layout `follow`, #44337). An older link has no `patterns`
//! and opens as it did: the next Update Links reads them, and only then can components follow one. So no step
//! is needed. The last release opens a design with either with a newer-format warning and keeps both fields
//! as they are when it saves the design; the copies stay where they were saved.
//! A pattern of a design linked in the linked one also has the faces of its holes there (`faces`) and a digest of
//! the path of each link between (`from`, kept beside `linked` too), and `stood` of the layout `follow` where the
//! copied hole itself was (`opening`). Without them the hole can't be picked, the pattern is found by its id and
//! name, and the components start to go with their hole at the next rebuild: no step for these either.
