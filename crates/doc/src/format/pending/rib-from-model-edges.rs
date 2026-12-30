//! A Rib or Web can carry `along`: the model edges and 3D sketch curves it runs along, each with
//! the id its walls' faces are named by, and a reference plane where they lie in many (#36518).
//! Its `sketch` is then 0 and `curves` lists those ids. Ribs on a sketch omit it and are saved as
//! before. The last release warns about the newer format and keeps the field on save, but the
//! feature fails there: it finds no sketch 0.
