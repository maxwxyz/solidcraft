# Open: one test that needs more memory than this container has

`hostile_params_never_panic` is in the unit tests of `solidcraft-engine`. Compiling them takes more than 13.7 GB here and was stopped by the memory limit (16 GB).

```
cargo test -p solidcraft-engine --lib --profile ci -- hostile_params_never_panic
```

- #40360: 8c02b272a8
- #40361: c1d14ccc35 (contains the one above, so one run here covers both)
