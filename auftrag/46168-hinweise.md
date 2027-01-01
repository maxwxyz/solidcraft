# Review notes on 46168

## 5118378659 solidcore/crates/solidcore-cadir/src/poles.rs:83

** Minor** · **Data Integrity & Integration** · **Quick win**

**Shared points can move to a pole that one of their vertices does not stand for.**

When two vertices reference one point and each seats on a different pole, the point moves to the pole of whichever vertex comes first in `ir.geometry.vertices`. The other vertex's pole is dropped without a check (`poles.rs:81-83`). The vertex that was dropped may end up far outside its own tolerance. In the example, vertex A (tolerance 0.001 mm) seats at `[0,0,0.001]`, and vertex B (tolerance 0.00001 mm) seats at `[0,0,-0.00001]`. Both share the point `[0,0,0]`. A comes first, so the point moves to `[0,0,0.001]`. That is 0.001 mm from B's original position, which is 100 times B's stated tolerance. The edges and face at B may then not meet B within tolerance.

The doc comment at `poles.rs:20-21` states the required rule: a vertex stays where its point is also another vertex's that does not stand for the pole. Apply that rule to every pair of seated vertices. Move a shared point only to a pole that every vertex sharing it stands for. Otherwise, keep the point where the file placed it. Add a test with two vertices on one point and different poles. The test should fail when the point moves outside either vertex's reach.

## 5118378663 solidcore/crates/solidcore-step/src/assembly/poles.rs:131

** Minor** · **Functional Correctness** · **Quick win**

**Keep exact-pole vertices available to the edge-collapse guard.**

Consider a radius-12 sphere whose meridian has two distinct vertices: one 0.0012 mm from the north pole and one exactly at the north pole. With stated accuracy 0.005 mm, this filter removes the exact-pole vertex. The guard at solidcore/crates/solidcore-step/src/assembly/poles.rs:223-224 then permits moving its neighbor onto the same point.

The edge retains two distinct vertex IDs at identical coordinates. The half-interval restriction prevents its curve interval from collapsing with them. Before this change, both vertices stayed at their distinct positions.

Keep exact-pole candidates in the map used by the guard. Skip their movement separately. Add a regression with a meridian split immediately before its pole.

