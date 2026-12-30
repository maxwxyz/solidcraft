# Interference and clearance checks refuse with "not enough available memory" in a container whose memory is only filled with file cache

### What happens

In a Linux container with a memory limit, Interference and `inspect.clearance` refuse to run, though almost all of the memory can be used:

> invalid parameters for `inspect.clearance`: not enough available memory (1 MiB available, need at least 256 MiB) to continue inspect.clearance; reduce the number of bodies/pairs or close other sessions

The design was two boxes of 10 mm that overlap. The advice does not help, since there is nothing to reduce and no other session. The same check on the same design works once the system has dropped its file cache.

### Steps

1. Run SolidCraft in a container with a memory limit (here 13.4 GiB, cgroup v1).
2. Read files of about that size in the same container, so that its file cache is full.
3. Add two overlapping boxes and compute Interference, or call `inspect.clearance`.

### Expected

The check runs. File cache is given back as soon as a program needs the memory.

### Measured

| | file cache full | file cache dropped |
|---|---|---|
| limit of the container | 14,338,281,472 bytes | 14,338,281,472 bytes |
| in use, as the container counts it | 14,338,220,032 bytes | 89,595,904 bytes |
| of that, memory of programs | 925,696 bytes | 966,656 bytes |
| of that, inactive file cache | 13,822,775,296 bytes | 557,056 bytes |
| available, as the system tells it | 15,402 MiB | 15,564 MiB |
| `inspect.clearance` on two boxes | refused, "1 MiB available" | 1 overlap, 500 mm³ |

The figures were read just before the app was started.

### Where it comes from

`available_memory_bytes` in `crates/kernel-solidcore/src/memory.rs` takes the smaller of the system's available memory and the container's limit less what it has in use. What it has in use includes the file cache. `clearance` refuses below 256 MiB, and below 8 GiB it also takes fewer threads, so a check may run slower than it has to long before it is refused. Checking a component copy and the clash review read the same figure.

The render code met the same thing and allows for the cache in `crates/render/src/job/host_memory.rs` (#33204). That code reads cgroup v2 only, so this container (cgroup v1) would not gain from it as it is.

The message begins with "invalid parameters for `inspect.clearance`", also in the Interference window. The parameters are fine, and the window's user never gave any.

### Version

0.77.0, built from main at `f7762d8760`, Linux x86-64. The window was the one of main; the engine had one unrelated constant moved for #39277. `memory.rs` is unchanged from main. Not checked on the last release, on a cgroup v2 container or on a computer without a container.
