# Native memory measurements

Executable size and runtime physical footprint measure different things. The
latter includes fonts, text layouts, native frameworks, GPU allocations and
Retina window surfaces. Reducing the executable alone does not remove those
allocations.

The October 26 optimization preserves the existing fonts, Unicode fallbacks,
Retina scale, blur, selectable logs, wrapping, scrollback and SSH behavior:

- System font files have one fixed, immutable process-lifetime backing store.
  egui can borrow it instead of copying owned font data into each parser.
- The font atlas grows within a 4096px texture limit, while respecting smaller
  GPU limits. This changes storage capacity, not text or window resolution.
- Backdrop resizing reads the captured framebuffer directly. It avoids another
  full-resolution RGBA allocation while keeping the same triangle filter and
  blur pixels. At 2560×1600, that copy occupied 16,384,000 bytes.
- Log messages reuse their measured text layout for selection and painting.
  Off-screen collapsed rows keep their measured scroll geometry without
  allocating timestamp, gutter and selection widgets.

## Measured results

Three fresh processes per scene, six seconds before sampling, same 1280×800
logical native window at 2× Retina scale, same Mac and release QA configuration.
These are medians of macOS `phys_footprint`, including compressed/graphics
accounting, expressed in decimal MB. RSS is recorded separately and is not used
as a substitute for Activity Monitor's memory figure.

| Synthetic scene | Before | After | Reduction |
| --- | ---: | ---: | ---: |
| Login with three hosts | 160.2 MB | 145.9 MB | 8.9% |
| Terminal workspace | 159.7 MB | 144.3 MB | 9.6% |
| Logs, 500 events and expanded JSON | 182.2 MB | 163.5 MB | 10.3% |

For the logs scene, median malloc-allocated memory also fell from approximately
45.1 MiB to 25.6 MiB (43%). This heap figure includes all process malloc zones;
it excludes the native graphics surfaces and is not the total application RAM.
The logs scene's median peak footprint was 251.8 MB before and 235.4 MB after.

Native IOSurface allocations still accounted for about 79 MB in these runs.
Real totals vary with window size, display scaling, terminal history, log data,
server workloads and macOS allocation behavior. These numbers establish a
repeatable reduction; they are not a fixed memory cap or a long-duration test
against a real server.

The login images were pixel-identical. The logs images were pixel-identical
excluding the live footer clock; the blur also has a direct pixel-equivalence
regression test. Both default and all-feature configurations pass 58 tests.

[Recorded samples and environment](benchmarks/memory-2026-10-26.json) contain the
complete three-run before/after series. One earlier exploratory process exited
before sampling and was excluded; the complete final series finished normally.

## Reproduce

Build isolated fixtures, then run the profiler against that executable:

```sh
./scripts/cargo.sh build --release --locked --offline --features qa
python3 scripts/profile-memory.py \
  --binary target/release/ssh-console \
  --output /tmp/console-memory --repeats 3
```

Keep the compiler, features, deployment target, window size, display scale and
sampling delay identical for before/after comparisons. The script opens only
known fixture scenes, captures `footprint`, `vmmap` and RSS, and closes only the
child PIDs it starts. It rejects normal production binaries. It does not use
saved profiles or connect to hosts. Native window/task-inspection permissions
may be needed. Package a normal build with `scripts/build-macos.sh` afterward;
the distributed app must not include QA fixtures.
