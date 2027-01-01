# 45987 und 45831: wo sie sich berühren

Probeweise zusammengeführt: `a0907aa3d7bdfc758cea75f6b47dfa8c01a1d60f` (45987) und `9350c12cd1fd7999daa794133f4d12d78aed74af` (45831). Ergebnis: 985 Tests bestanden, 0 gescheitert, 6 übersprungen (`dialogs_move`, `dialogs_align`, `viewport::`).

Zwei Konflikte, beide in `build_highlight_with_projection` in `crates/ui-egui/src/viewport.rs`. Sonst führt Git alles selbst zusammen. Move from pivot sucht die Kante am ruhenden Teil und verschiebt erst die Linie. Alle anderen Typen suchen sie am schon verschobenen Teil. Diese Trennung muss bleiben.

**1. Gewählte Kante** (`Sel::Edge`), nach `let m = resting(b);`:

```rust
                    // The point is where the design has the edge (`displayed_selection_in`): the whole
                    // move carries it, as it carries the mesh.
                    let moved = carry(b).filter(|_| !on_moved(body));
                    let point = moved.map_or(*point, |c| solidcraft_engine::doc::apply_point(&c, *point));
```

**2. Kante unter dem Zeiger** (`Hit::Edge`):

```rust
                // A pick whose row is under the pointer keeps its point where the current type's move
                // starts from.
                let on_row = app.dialog.as_ref().is_some_and(|d| d.list_hover.is_some());
                let (m, mid) = match aligned {
                    Some(_) if on_moved(body) => (resting(b), crate::dialogs_move::from_pivot::resting_point(app, *mid)),
                    _ if on_row && carry(b).is_some() => (drawn(b), crate::dialogs_move::shown_point(app, body, *mid)),
                    _ => (drawn(b), *mid),
                };
```
