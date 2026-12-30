Title: CLI test for the software graphics policy fails instead of skipping where EGL is not installed

## What happens

`snapshot_camera::linux_software_policy_finds_opengl_llvmpipe_without_vulkan_icd` in `apps/solidcraft-cli/tests/snapshot_camera.rs` is meant to return early on a machine without the OpenGL runtime libraries. In a container that has `libGL.so.1` and Mesa's gallium library but no `libEGL.so.1`, it fails:

```
gpu --policy software failed unexpectedly: exit Some(1)
stdout: {"adapters": [], "backends": "Backends(VULKAN | GL)", "chosen": null, "lands_on": null, "policy": "software", "renderer": null}
stderr: error: no adapter qualifies under the software policy
```

The early return looks for `No OpenGL context`, `libGL.so` or `libEGL.so` in the error output. None of them is printed here, so the test takes the missing library for a fault.

## Expected

The test is skipped where the machine has no EGL library, for example when no adapter at all is listed and `libEGL.so.1` cannot be found. It still fails where EGL is there and llvmpipe is not found.

## Steps

1. On Linux without `libEGL.so.1` (`ldconfig -p | grep libEGL` prints nothing), run `cargo test -p solidcraft-cli --test integration linux_software_policy`.

## Checked

Seen on Ubuntu 24.04 x86-64 on branch `claude/thin-revolve-and-sweep`. `snapshot_camera.rs` there is the same as in its base `5bd6eb14b8`. The test was not run on that base or on the latest `main`. That the missing EGL library is the cause is read from the test and the installed libraries; it was not tried with EGL installed.
