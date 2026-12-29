# Dependencies

Every library Paritas Installer is built from, for tracking
vulnerabilities: check the crates and versions below against advisories
([RustSec](https://rustsec.org/), or `cargo audit` in this folder). The
tree is Linux's; Windows and macOS have the platform's crates named in the
table instead.

**Generated** by `tools/deps/update-deps.py`: do not edit by hand. Run it
after any change to `Cargo.toml` or `Cargo.lock` and commit the result with
the change; `--check` fails when this file is out of date.

## Rust crates (paritas-installer)

436 packages from `Cargo.lock`. *Shipped*: *yes* if it is built
into the program that ships (x86_64-unknown-linux-gnu); *build* if it only
runs while building it (build scripts, code generators); *no* if it
is for tests or other platforms only.

| Crate | Version | Source | License | Used by | Kind | Platforms | Shipped |
|---|---|---|---|---|---|---|---|
| ab_glyph | 0.2.33 | crates.io | Apache-2.0 | epaint | normal | all | yes |
| ab_glyph_rasterizer | 0.1.10 | crates.io | Apache-2.0 | ab_glyph | normal | all | yes |
| adler2 | 2.0.1 | crates.io | 0BSD OR MIT OR Apache-2.0 | miniz_oxide | normal | all | yes |
| ahash | 0.8.17 | crates.io | MIT OR Apache-2.0 | eframe, egui, egui-wgpu, egui-winit, egui_glow, epaint, winit | normal | all, cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))) | yes |
| android-activity | 0.6.2 | crates.io | MIT OR Apache-2.0 | winit | normal | cfg(target_os = "android") | yes |
| android_system_properties | 0.1.7 | crates.io | MIT OR Apache-2.0 | android-activity, iana-time-zone, jni, wgpu-hal | normal | all, cfg(target_os = "android") | yes |
| arboard | 3.7.0 | crates.io | MIT OR Apache-2.0 | egui-winit | normal | cfg(not(target_os = "android")) | yes |
| argon2 | 0.5.3 | crates.io | MIT OR Apache-2.0 | paritas-installer | normal | all | yes |
| arrayvec | 0.7.9 | crates.io | MIT OR Apache-2.0 | naga, wgpu, wgpu-core, wgpu-hal | normal | all | yes |
| as-raw-xcb-connection | 1.0.1 | crates.io | MIT OR Apache-2.0 | x11rb | normal | all | yes |
| ash | 0.38.0+1.3.281 | crates.io | MIT OR Apache-2.0 | wgpu-hal | normal | cfg(not(target_arch = "wasm32")) | yes |
| ashpd | 0.11.1 | crates.io | MIT | rfd | normal | cfg(any(target_os = "linux", target_os = "freebsd", target_os = "dragonfly", target_os = "netbsd", target_os = "openbsd")) | yes |
| async-broadcast | 0.7.2 | crates.io | MIT OR Apache-2.0 | zbus | normal | all | yes |
| async-channel | 2.5.0 | crates.io | Apache-2.0 OR MIT | async-process, blocking | normal | all, cfg(any(windows, target_os = "linux")) | yes |
| async-executor | 1.14.1 | crates.io | Apache-2.0 OR MIT | zbus | normal | all | yes |
| async-fs | 2.3.0 | crates.io | Apache-2.0 OR MIT | ashpd | normal | all | yes |
| async-io | 2.7.0 | crates.io | Apache-2.0 OR MIT | async-net, async-process, async-signal, zbus | normal | Unix, all | yes |
| async-lock | 3.5.0 | crates.io | Apache-2.0 OR MIT | async-fs, async-process, async-signal, zbus | normal | Unix, Windows, all | yes |
| async-net | 2.0.0 | crates.io | Apache-2.0 OR MIT | ashpd | normal | all | yes |
| async-process | 2.6.0 | crates.io | Apache-2.0 OR MIT | zbus | normal | all | yes |
| async-recursion | 1.2.0 | crates.io | MIT OR Apache-2.0 | zbus | normal | Unix, Windows | yes |
| async-signal | 0.2.15 | crates.io | Apache-2.0 OR MIT | async-process | normal | Unix | yes |
| async-task | 4.8.0 | crates.io | Apache-2.0 OR MIT | async-executor, async-process, blocking, zbus | normal | all, cfg(any(windows, target_os = "linux")) | yes |
| async-trait | 0.1.92 | crates.io | MIT OR Apache-2.0 | zbus | normal | all | yes |
| atomic-waker | 1.1.2 | crates.io | Apache-2.0 OR MIT | async-signal, piper, winit | normal | Windows, all, cfg(all(target_family = "wasm", target_feature = "atomics")) | yes |
| autocfg | 1.5.2 | crates.io | Apache-2.0 OR MIT | async-io, memoffset, num-traits | build | all | build |
| aws-lc-rs | 1.20.0 | crates.io | ISC AND (Apache-2.0 OR ISC) | paritas-installer, rustls, rustls-webpki | dev, normal | all | yes |
| aws-lc-sys | 0.48.0 | crates.io | ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0) | aws-lc-rs | normal | all | yes |
| base64 | 0.23.1 | crates.io | MIT OR Apache-2.0 | paritas-installer, plist, ureq, ureq-proto | dev, normal | all | yes |
| base64ct | 1.8.3 | crates.io | Apache-2.0 OR MIT | argon2, password-hash, sha-crypt | normal | all | yes |
| bit-set | 0.8.0 | crates.io | Apache-2.0 OR MIT | naga | normal | all | yes |
| bit-vec | 0.8.0 | crates.io | Apache-2.0 OR MIT | bit-set, wgpu-core | normal | all | yes |
| bitflags | 1.3.2 | crates.io | MIT/Apache-2.0 | core-graphics, core-graphics-types, redox_syscall | normal | all | yes |
| bitflags | 2.13.2 | crates.io | MIT OR Apache-2.0 | android-activity, calloop, dispatch2, egui, glutin, gpu-alloc, gpu-alloc-types, gpu-descriptor, gpu-descriptor-types, libredox, metal, naga, ndk, nix, objc2-app-kit, objc2-cloud-kit, objc2-core-data, objc2-core-foundation, objc2-core-graphics, objc2-foundation, objc2-io-surface, objc2-metal, objc2-quartz-core, objc2-ui-kit, objc2-user-notifications, png, redox_syscall, rustix, smithay-client-toolkit, spirv, wayland-client, wayland-csd-frame, wayland-protocols, wayland-protocols-experimental, wayland-protocols-misc, wayland-protocols-plasma, wayland-protocols-wlr, wgpu, wgpu-core, wgpu-hal, wgpu-types, winit, xkbcommon-dl | normal | all | yes |
| blake2 | 0.10.6 | crates.io | MIT OR Apache-2.0 | argon2 | normal | all | yes |
| block | 0.1.6 | crates.io | MIT | metal | normal | all | yes |
| block-buffer | 0.10.4 | crates.io | MIT OR Apache-2.0 | digest | normal | all | yes |
| block2 | 0.5.1 | crates.io | MIT | objc2-app-kit, objc2-cloud-kit, objc2-contacts, objc2-core-data, objc2-core-image, objc2-core-location, objc2-foundation, objc2-link-presentation, objc2-metal, objc2-quartz-core, objc2-ui-kit, objc2-uniform-type-identifiers, objc2-user-notifications, winit | normal | all, cfg(any(target_os = "ios", target_os = "macos")) | yes |
| block2 | 0.6.2 | crates.io | MIT | dispatch2, objc2-app-kit, rfd | normal | all, cfg(target_os = "macos") | yes |
| blocking | 1.7.0 | crates.io | Apache-2.0 OR MIT | async-fs, async-net, async-process, zbus | normal | Windows, all | yes |
| bumpalo | 3.20.4 | crates.io | MIT OR Apache-2.0 | wasm-bindgen-macro-support, zopfli | normal | all | yes |
| bytemuck | 1.25.2 | crates.io | Zlib OR Apache-2.0 OR MIT | ecolor, eframe, egui-wgpu, egui-winit, egui_glow, emath, epaint, image, wgpu-hal, winit | normal | all, cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))), cfg(target_arch = "wasm32") | yes |
| bytemuck_derive | 1.12.1 | crates.io | Zlib OR Apache-2.0 OR MIT | bytemuck | normal | all | yes |
| byteorder-lite | 0.1.0 | crates.io | Unlicense OR MIT | image | normal | all | yes |
| bytes | 1.12.2 | crates.io | MIT | http | normal | all | yes |
| calloop | 0.13.0 | crates.io | MIT | calloop-wayland-source, smithay-client-toolkit, winit | normal | all, cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))) | yes |
| calloop | 0.14.5 | crates.io | MIT | calloop-wayland-source, smithay-client-toolkit | normal | all | yes |
| calloop-wayland-source | 0.3.0 | crates.io | MIT | smithay-client-toolkit | normal | all | yes |
| calloop-wayland-source | 0.4.2 | crates.io | MIT | smithay-client-toolkit | normal | all | yes |
| cc | 1.15.0 | crates.io | MIT OR Apache-2.0 | android-activity, aws-lc-sys, cmake, iana-time-zone-haiku, ring, wayland-backend | build, normal | all | build |
| cfg-if | 1.0.5 | crates.io | MIT OR Apache-2.0 | ahash, async-io, async-process, async-signal, crc32fast, filetime, getrandom, half, jni, js-sys, libloading, nix, parking_lot_core, polling, ring, sha2, wasm-bindgen | normal | Unix, all | yes |
| cfg_aliases | 0.2.2 | crates.io | MIT | glutin, glutin-winit, naga, nix, wgpu, wgpu-core, wgpu-hal, winit | build | all | build |
| cgl | 0.3.2 | crates.io | MIT / Apache-2.0 | glutin | normal | cfg(any(target_os = "macos")) | yes |
| clipboard-win | 5.5.0 | crates.io | BSL-1.0 | arboard | normal | Windows | no |
| cmake | 0.1.58 | crates.io | MIT OR Apache-2.0 | aws-lc-sys | build | all | build |
| codespan-reporting | 0.11.1 | crates.io | Apache-2.0 | naga | normal | all | yes |
| concurrent-queue | 2.5.0 | crates.io | Apache-2.0 OR MIT | async-channel, async-executor, async-io, polling, winit | normal | Windows, all, cfg(all(target_family = "wasm", target_feature = "atomics")) | yes |
| constant_time_eq | 0.6.2 | crates.io | CC0-1.0 OR MIT-0 OR Apache-2.0 | zip | normal | all | yes |
| core-foundation | 0.9.4 | crates.io | MIT OR Apache-2.0 | core-graphics, core-graphics-types, winit | normal | all, cfg(any(target_os = "ios", target_os = "macos")) | yes |
| core-foundation-sys | 0.8.7 | crates.io | MIT OR Apache-2.0 | core-foundation, iana-time-zone | normal | all, cfg(target_vendor = "apple") | yes |
| core-graphics | 0.23.2 | crates.io | MIT OR Apache-2.0 | winit | normal | cfg(target_os = "macos") | yes |
| core-graphics-types | 0.1.3 | crates.io | MIT OR Apache-2.0 | core-graphics, metal, wgpu-hal | normal | all, cfg(target_vendor = "apple") | yes |
| cpufeatures | 0.2.17 | crates.io | MIT OR Apache-2.0 | argon2, sha2 | normal | cfg(any(target_arch = "aarch64", target_arch = "x86_64", target_arch = "x86")), cfg(any(target_arch = "x86", target_arch = "x86_64")) | yes |
| crc32fast | 1.5.6 | crates.io | MIT OR Apache-2.0 | flate2, paritas-installer, png, zip, zopfli | normal | all | yes |
| crossbeam-utils | 0.8.23 | crates.io | MIT OR Apache-2.0 | concurrent-queue | normal | all | yes |
| crunchy | 0.2.4 | crates.io | MIT | half | normal | cfg(target_arch = "spirv") | yes |
| crypto-common | 0.1.7 | crates.io | MIT OR Apache-2.0 | digest | normal | all | yes |
| cursor-icon | 1.2.0 | crates.io | MIT OR Apache-2.0 OR Zlib | smithay-client-toolkit, wayland-csd-frame, winit | normal | all | yes |
| deranged | 0.5.9 | crates.io | MIT OR Apache-2.0 | time | normal | all | yes |
| digest | 0.10.7 | crates.io | MIT OR Apache-2.0 | blake2, sha2 | normal | all | yes |
| dispatch | 0.2.0 | crates.io | MIT | objc2-foundation | normal | all | yes |
| dispatch2 | 0.3.1 | crates.io | Zlib OR Apache-2.0 OR MIT | glutin, objc2-core-foundation, objc2-core-graphics, rfd | normal | all, cfg(any(target_os = "macos")), cfg(target_os = "macos") | yes |
| displaydoc | 0.2.7 | crates.io | MIT OR Apache-2.0 | icu_collections, icu_locale_core, icu_properties, icu_provider, tinystr, zerotrie | normal | all | yes |
| dlib | 0.5.3 | crates.io | MIT | wayland-sys, xkbcommon-dl | normal | all | yes |
| document-features | 0.2.12 | crates.io | MIT OR Apache-2.0 | eframe, egui-wgpu, wgpu, wgpu-core | normal | all | yes |
| downcast-rs | 1.2.1 | crates.io | MIT/Apache-2.0 | wayland-backend | normal | all | yes |
| dpi | 0.1.2 | crates.io | Apache-2.0 AND MIT | winit | normal | all | yes |
| dunce | 1.0.5 | crates.io | CC0-1.0 OR MIT-0 OR Apache-2.0 | aws-lc-sys | build | all | build |
| ecolor | 0.31.1 | crates.io | MIT OR Apache-2.0 | epaint | normal | all | yes |
| eframe | 0.31.1 | crates.io | MIT OR Apache-2.0 | paritas-installer | normal | all | yes |
| egui | 0.31.1 | crates.io | MIT OR Apache-2.0 | eframe, egui-wgpu, egui-winit, egui_glow | normal | all | yes |
| egui-wgpu | 0.31.1 | crates.io | MIT OR Apache-2.0 | eframe | normal | cfg(not(target_arch = "wasm32")), cfg(target_arch = "wasm32") | yes |
| egui-winit | 0.31.1 | crates.io | MIT OR Apache-2.0 | eframe | normal | cfg(not(target_arch = "wasm32")) | yes |
| egui_glow | 0.31.1 | crates.io | MIT OR Apache-2.0 | eframe | normal | all | yes |
| emath | 0.31.1 | crates.io | MIT OR Apache-2.0 | ecolor, egui, epaint | normal | all | yes |
| endi | 1.1.1 | crates.io | MIT | zvariant | normal | all | yes |
| enumflags2 | 0.7.12 | crates.io | MIT OR Apache-2.0 | ashpd, zbus, zvariant | normal | all | yes |
| enumflags2_derive | 0.7.12 | crates.io | MIT OR Apache-2.0 | enumflags2 | normal | all | yes |
| epaint | 0.31.1 | crates.io | MIT OR Apache-2.0 | egui, egui-wgpu | normal | all | yes |
| epaint_default_fonts | 0.31.1 | crates.io | (MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0 | epaint | normal | all | yes |
| equivalent | 1.0.3 | crates.io | Apache-2.0 OR MIT | indexmap | normal | all | yes |
| errno | 0.3.15 | crates.io | MIT OR Apache-2.0 | rustix, signal-hook-registry | normal | Windows, all, cfg(all(not(rustix_use_libc), not(miri), target_os = "linux", any(target_endian = "little", any(target_arch = "s390x", target_arch = "powerpc")), any(target_arch = "arm", all(target_arch = "aarch64", target_pointer_width = "64"), target_arch = "riscv64", all(rustix_use_experimental_asm, target_arch = "powerpc"), all(rustix_use_experimental_asm, target_arch = "powerpc64"), all(rustix_use_experimental_asm, target_arch = "s390x"), all(rustix_use_experimental_asm, target_arch = "mips"), all(rustix_use_experimental_asm, target_arch = "mips32r6"), all(rustix_use_experimental_asm, target_arch = "mips64"), all(rustix_use_experimental_asm, target_arch = "mips64r6"), target_arch = "x86", all(target_arch = "x86_64", target_pointer_width = "64")))), cfg(all(not(rustix_use_libc), not(miri), target_os = "linux", any(target_endian = "little", target_arch = "s390x"), any(target_arch = "arm", all(target_arch = "aarch64", target_pointer_width = "64"), target_arch = "riscv64", all(rustix_use_experimental_asm, target_arch = "powerpc64"), all(rustix_use_experimental_asm, target_arch = "s390x"), all(rustix_use_experimental_asm, target_arch = "mips"), all(rustix_use_experimental_asm, target_arch = "mips32r6"), all(rustix_use_experimental_asm, target_arch = "mips64"), all(rustix_use_experimental_asm, target_arch = "mips64r6"), target_arch = "x86", all(target_arch = "x86_64", target_pointer_width = "64")))), cfg(all(not(windows), any(rustix_use_libc, miri, not(all(target_os = "linux", any(target_endian = "little", any(target_arch = "s390x", target_arch = "powerpc")), any(target_arch = "arm", all(target_arch = "aarch64", target_pointer_width = "64"), target_arch = "riscv64", all(rustix_use_experimental_asm, target_arch = "powerpc"), all(rustix_use_experimental_asm, target_arch = "powerpc64"), all(rustix_use_experimental_asm, target_arch = "s390x"), all(rustix_use_experimental_asm, target_arch = "mips"), all(rustix_use_experimental_asm, target_arch = "mips32r6"), all(rustix_use_experimental_asm, target_arch = "mips64"), all(rustix_use_experimental_asm, target_arch = "mips64r6"), target_arch = "x86", all(target_arch = "x86_64", target_pointer_width = "64"))))))), cfg(all(not(windows), any(rustix_use_libc, miri, not(all(target_os = "linux", any(target_endian = "little", target_arch = "s390x"), any(target_arch = "arm", all(target_arch = "aarch64", target_pointer_width = "64"), target_arch = "riscv64", all(rustix_use_experimental_asm, target_arch = "powerpc64"), all(rustix_use_experimental_asm, target_arch = "s390x"), all(rustix_use_experimental_asm, target_arch = "mips"), all(rustix_use_experimental_asm, target_arch = "mips32r6"), all(rustix_use_experimental_asm, target_arch = "mips64"), all(rustix_use_experimental_asm, target_arch = "mips64r6"), target_arch = "x86", all(target_arch = "x86_64", target_pointer_width = "64"))))))) | yes |
| error-code | 3.4.0 | crates.io | BSL-1.0 | clipboard-win | normal | Windows | no |
| event-listener | 5.4.2 | crates.io | Apache-2.0 OR MIT | async-broadcast, async-lock, async-process, event-listener-strategy, zbus | normal | all | yes |
| event-listener-strategy | 0.5.4 | crates.io | Apache-2.0 OR MIT | async-broadcast, async-channel, async-lock | normal | all | yes |
| fastrand | 2.5.0 | crates.io | Apache-2.0 OR MIT | async-executor, futures-lite, piper, tempfile | normal | all | yes |
| fax | 0.2.7 | crates.io | MIT | tiff | normal | all | yes |
| fdeflate | 0.3.7 | crates.io | MIT OR Apache-2.0 | png | normal | all | yes |
| filetime | 0.2.30 | crates.io | MIT/Apache-2.0 | tar | normal | all | yes |
| find-msvc-tools | 0.1.18 | crates.io | MIT OR Apache-2.0 | cc | normal | all | build |
| flate2 | 1.1.11 | crates.io | MIT OR Apache-2.0 | png, tiff, zip | normal | all | yes |
| foldhash | 0.1.5 | crates.io | Zlib | hashbrown | normal | all | yes |
| foreign-types | 0.5.0 | crates.io | MIT/Apache-2.0 | core-graphics, metal | normal | all | yes |
| foreign-types-macros | 0.2.4 | crates.io | MIT/Apache-2.0 | foreign-types | normal | all | yes |
| foreign-types-shared | 0.3.1 | crates.io | MIT/Apache-2.0 | foreign-types | normal | all | yes |
| form_urlencoded | 1.2.3 | crates.io | MIT OR Apache-2.0 | url | normal | all | yes |
| futures-channel | 0.3.34 | crates.io | MIT OR Apache-2.0 | ashpd | normal | all | yes |
| futures-core | 0.3.34 | crates.io | MIT OR Apache-2.0 | async-broadcast, async-channel, async-signal, futures-channel, futures-lite, futures-util, ordered-stream, zbus | normal | all | yes |
| futures-io | 0.3.34 | crates.io | MIT OR Apache-2.0 | async-io, async-signal, blocking, futures-lite, futures-util, piper | normal | Unix, all | yes |
| futures-lite | 2.7.0 | crates.io | Apache-2.0 OR MIT | async-executor, async-fs, async-io, async-net, async-process, blocking, zbus | normal | all, cfg(target_family = "wasm") | yes |
| futures-macro | 0.3.34 | crates.io | MIT OR Apache-2.0 | futures-util | normal | all | yes |
| futures-task | 0.3.34 | crates.io | MIT OR Apache-2.0 | futures-util | normal | all | yes |
| futures-util | 0.3.34 | crates.io | MIT OR Apache-2.0 | ashpd, js-sys | normal | all | yes |
| generic-array | 0.14.7 | crates.io | MIT | block-buffer, crypto-common | normal | all | yes |
| gethostname | 1.1.0 | crates.io | Apache-2.0 | x11rb | normal | all | yes |
| getrandom | 0.2.17 | crates.io | MIT OR Apache-2.0 | rand_core, ring | normal | all | yes |
| getrandom | 0.3.4 | crates.io | MIT OR Apache-2.0 | paritas-installer, rand_core | normal | all | yes |
| getrandom | 0.4.4 | crates.io | MIT OR Apache-2.0 | ahash, jobserver, tempfile, zip | normal | Windows, all, cfg(any(unix, windows, target_os = "wasi")), cfg(not(target_arch = "wasm32")), cfg(target_arch = "wasm32") | yes |
| gl_generator | 0.14.0 | crates.io | Apache-2.0 | glutin_egl_sys, glutin_glx_sys, glutin_wgl_sys | build | all | build |
| glow | 0.16.0 | crates.io | MIT OR Apache-2.0 OR Zlib | eframe, egui_glow, wgpu-hal | normal | all | yes |
| glutin | 0.32.3 | crates.io | Apache-2.0 | eframe, glutin-winit | normal | all, cfg(not(target_arch = "wasm32")) | yes |
| glutin-winit | 0.5.0 | crates.io | MIT | eframe | normal | cfg(not(target_arch = "wasm32")) | yes |
| glutin_egl_sys | 0.7.1 | crates.io | Apache-2.0 | glutin | normal | Windows, cfg(any(target_os = "linux", target_os = "freebsd", target_os = "dragonfly", target_os = "netbsd", target_os = "openbsd")), cfg(target_os = "android") | yes |
| glutin_glx_sys | 0.6.1 | crates.io | Apache-2.0 | glutin | normal | cfg(any(target_os = "linux", target_os = "freebsd", target_os = "dragonfly", target_os = "netbsd", target_os = "openbsd")) | yes |
| glutin_wgl_sys | 0.6.1 | crates.io | Apache-2.0 | glutin, wgpu-hal | normal | Windows | no |
| gpu-alloc | 0.6.2 | crates.io | MIT OR Apache-2.0 | wgpu-hal | normal | cfg(not(target_arch = "wasm32")) | yes |
| gpu-alloc-types | 0.3.1 | crates.io | MIT OR Apache-2.0 | gpu-alloc | normal | all | yes |
| gpu-descriptor | 0.3.2 | crates.io | MIT OR Apache-2.0 | wgpu-hal | normal | cfg(not(target_arch = "wasm32")) | yes |
| gpu-descriptor-types | 0.2.0 | crates.io | MIT OR Apache-2.0 | gpu-descriptor | normal | all | yes |
| half | 2.7.1 | crates.io | MIT OR Apache-2.0 | tiff | normal | all | yes |
| hashbrown | 0.15.5 | crates.io | MIT OR Apache-2.0 | gpu-descriptor | normal | all | yes |
| hashbrown | 0.17.2 | crates.io | MIT OR Apache-2.0 | indexmap | normal | all | yes |
| heck | 0.5.0 | crates.io | MIT OR Apache-2.0 | strum_macros | normal | all | yes |
| hermit-abi | 0.5.3 | crates.io | MIT OR Apache-2.0 | polling | normal | cfg(target_os = "hermit") | yes |
| hex | 0.4.3 | crates.io | MIT OR Apache-2.0 | zbus | normal | all | yes |
| hexf-parse | 0.2.1 | crates.io | CC0-1.0 | naga | normal | all | yes |
| http | 1.6.0 | crates.io | MIT OR Apache-2.0 | ureq-proto | normal | all | yes |
| httparse | 1.10.1 | crates.io | MIT OR Apache-2.0 | ureq-proto | normal | all | yes |
| iana-time-zone | 0.1.65 | crates.io | MIT OR Apache-2.0 | paritas-installer | normal | all | yes |
| iana-time-zone-haiku | 0.1.2 | crates.io | MIT OR Apache-2.0 | iana-time-zone | normal | cfg(target_os = "haiku") | yes |
| icu_collections | 2.4.0 | crates.io | Unicode-3.0 | icu_normalizer, icu_properties | normal | all | yes |
| icu_locale_core | 2.4.0 | crates.io | Unicode-3.0 | icu_properties, icu_provider | normal | all | yes |
| icu_normalizer | 2.4.0 | crates.io | Unicode-3.0 | idna_adapter | normal | all | yes |
| icu_normalizer_data | 2.4.0 | crates.io | Unicode-3.0 | icu_normalizer | normal | all | yes |
| icu_properties | 2.4.0 | crates.io | Unicode-3.0 | icu_normalizer, idna_adapter | normal | all | yes |
| icu_properties_data | 2.4.0 | crates.io | Unicode-3.0 | icu_properties | normal | all | yes |
| icu_provider | 2.4.0 | crates.io | Unicode-3.0 | icu_normalizer, icu_properties | normal | all | yes |
| idna | 1.1.0 | crates.io | MIT OR Apache-2.0 | url | normal | all | yes |
| idna_adapter | 1.2.2 | crates.io | Apache-2.0 OR MIT | idna | normal | all | yes |
| image | 0.25.10 | crates.io | MIT OR Apache-2.0 | arboard, eframe | normal | Windows, cfg(all(unix, not(any(target_os = "macos", target_os = "android", target_os = "emscripten")))), cfg(not(target_arch = "wasm32")), cfg(target_arch = "wasm32"), cfg(target_os = "macos") | yes |
| indexmap | 2.15.0 | crates.io | Apache-2.0 OR MIT | naga, plist, toml, toml_edit, wgpu-core, zip | normal | all | yes |
| itoa | 1.0.19 | crates.io | MIT OR Apache-2.0 | http, serde_json | normal | all | yes |
| jni | 0.22.5 | crates.io | MIT OR Apache-2.0 | android-activity, webbrowser | normal | all, cfg(target_os = "android") | yes |
| jni-macros | 0.22.5 | crates.io | MIT OR Apache-2.0 | jni | normal | all | yes |
| jni-sys | 0.3.1 | crates.io | MIT OR Apache-2.0 | ndk, ndk-sys | normal | all | yes |
| jni-sys | 0.4.1 | crates.io | MIT OR Apache-2.0 | jni, jni-sys | normal | all | yes |
| jni-sys-macros | 0.4.1 | crates.io | MIT OR Apache-2.0 | jni-sys | normal | all | yes |
| jobserver | 0.1.36 | crates.io | MIT OR Apache-2.0 | cc | normal | all | build |
| js-sys | 0.3.107 | crates.io | MIT OR Apache-2.0 | eframe, getrandom, glow, iana-time-zone, rfd, uuid, wasm-bindgen-futures, web-sys, web-time, wgpu, wgpu-hal, wgpu-types, winit | normal | all, cfg(all(target_arch = "wasm32", not(target_os = "emscripten"))), cfg(all(target_arch = "wasm32", target_os = "unknown")), cfg(all(target_family = "wasm", any(target_os = "unknown", target_os = "none"), target_feature = "atomics")), cfg(all(target_family = "wasm", target_os = "unknown")), cfg(target_arch = "wasm32"), cfg(target_family = "wasm") | yes |
| khronos-egl | 6.0.0 | crates.io | MIT/Apache-2.0 | wgpu-hal | normal | cfg(not(target_arch = "wasm32")), cfg(target_os = "emscripten") | yes |
| khronos_api | 3.1.0 | crates.io | Apache-2.0 | gl_generator | normal | all | build |
| libc | 0.2.192 | crates.io | MIT OR Apache-2.0 | android-activity, android_system_properties, cc, cgl, core-foundation, core-graphics, core-graphics-types, cpufeatures, dispatch2, errno, filetime, getrandom, jobserver, khronos-egl, libredox, malloc_buf, memmap2, nix, objc2-app-kit, objc2-foundation, orbclient, paritas-installer, parking_lot_core, rand, ring, rustix, signal-hook-registry, smithay-client-toolkit, smithay-clipboard, tar, wgpu-hal, winit, x11-dl, x11rb, zbus, zip | normal | Unix, aarch64-linux-android, all, cfg(all(all(target_arch = "aarch64", target_endian = "little"), target_vendor = "apple", any(target_os = "ios", target_os = "macos", target_os = "tvos", target_os = "visionos", target_os = "watchos"))), cfg(all(any(all(target_arch = "aarch64", target_endian = "little"), all(target_arch = "arm", target_endian = "little")), any(target_os = "android", target_os = "linux"))), cfg(all(any(target_os = "linux", target_os = "android"), not(any(all(target_os = "linux", target_env = ""), getrandom_backend = "custom", getrandom_backend = "linux_raw", getrandom_backend = "rdrand", getrandom_backend = "rndr")))), cfg(all(not(rustix_use_libc), not(miri), target_os = "linux", any(target_endian = "little", any(target_arch = "s390x", target_arch = "powerpc")), any(target_arch = "arm", all(target_arch = "aarch64", target_pointer_width = "64"), target_arch = "riscv64", all(rustix_use_experimental_asm, target_arch = "powerpc"), all(rustix_use_experimental_asm, target_arch = "powerpc64"), all(rustix_use_experimental_asm, target_arch = "s390x"), all(rustix_use_experimental_asm, target_arch = "mips"), all(rustix_use_experimental_asm, target_arch = "mips32r6"), all(rustix_use_experimental_asm, target_arch = "mips64"), all(rustix_use_experimental_asm, target_arch = "mips64r6"), target_arch = "x86", all(target_arch = "x86_64", target_pointer_width = "64")))), cfg(all(not(rustix_use_libc), not(miri), target_os = "linux", any(target_endian = "little", target_arch = "s390x"), any(target_arch = "arm", all(target_arch = "aarch64", target_pointer_width = "64"), target_arch = "riscv64", all(rustix_use_experimental_asm, target_arch = "powerpc64"), all(rustix_use_experimental_asm, target_arch = "s390x"), all(rustix_use_experimental_asm, target_arch = "mips"), all(rustix_use_experimental_asm, target_arch = "mips32r6"), all(rustix_use_experimental_asm, target_arch = "mips64"), all(rustix_use_experimental_asm, target_arch = "mips64r6"), target_arch = "x86", all(target_arch = "x86_64", target_pointer_width = "64")))), cfg(all(not(windows), any(rustix_use_libc, miri, not(all(target_os = "linux", any(target_endian = "little", any(target_arch = "s390x", target_arch = "powerpc")), any(target_arch = "arm", all(target_arch = "aarch64", target_pointer_width = "64"), target_arch = "riscv64", all(rustix_use_experimental_asm, target_arch = "powerpc"), all(rustix_use_experimental_asm, target_arch = "powerpc64"), all(rustix_use_experimental_asm, target_arch = "s390x"), all(rustix_use_experimental_asm, target_arch = "mips"), all(rustix_use_experimental_asm, target_arch = "mips32r6"), all(rustix_use_experimental_asm, target_arch = "mips64"), all(rustix_use_experimental_asm, target_arch = "mips64r6"), target_arch = "x86", all(target_arch = "x86_64", target_pointer_width = "64"))))))), cfg(all(not(windows), any(rustix_use_libc, miri, not(all(target_os = "linux", any(target_endian = "little", target_arch = "s390x"), any(target_arch = "arm", all(target_arch = "aarch64", target_pointer_width = "64"), target_arch = "riscv64", all(rustix_use_experimental_asm, target_arch = "powerpc64"), all(rustix_use_experimental_asm, target_arch = "s390x"), all(rustix_use_experimental_asm, target_arch = "mips"), all(rustix_use_experimental_asm, target_arch = "mips32r6"), all(rustix_use_experimental_asm, target_arch = "mips64"), all(rustix_use_experimental_asm, target_arch = "mips64r6"), target_arch = "x86", all(target_arch = "x86_64", target_pointer_width = "64"))))))), cfg(all(target_arch = "aarch64", target_os = "linux")), cfg(all(target_arch = "aarch64", target_vendor = "apple")), cfg(all(target_arch = "loongarch64", target_os = "linux")), cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))), cfg(any(target_os = "dragonfly", target_os = "freebsd", target_os = "hurd", target_os = "illumos", target_os = "cygwin", all(target_os = "horizon", target_arch = "arm"))), cfg(any(target_os = "dragonfly", target_os = "freebsd", target_os = "hurd", target_os = "illumos", target_os = "cygwin", target_os = "nuttx", all(target_os = "horizon", target_arch = "arm"))), cfg(any(target_os = "haiku", target_os = "nto", target_os = "aix", target_os = "qnx")), cfg(any(target_os = "haiku", target_os = "redox", target_os = "nto", target_os = "aix")), cfg(any(target_os = "ios", target_os = "visionos", target_os = "watchos", target_os = "tvos")), cfg(any(target_os = "macos", target_os = "ios", target_os = "visionos", target_os = "watchos", target_os = "tvos")), cfg(any(target_os = "macos", target_os = "openbsd", target_os = "vita", target_os = "emscripten")), cfg(any(target_os = "openbsd", target_os = "vita", target_os = "emscripten")), cfg(target_os = "android"), cfg(target_os = "hermit"), cfg(target_os = "netbsd"), cfg(target_os = "redox"), cfg(target_os = "solaris"), cfg(target_os = "vxworks"), cfg(target_os = "wasi") | yes |
| libloading | 0.8.9 | crates.io | ISC | ash, dlib, glutin, khronos-egl, wgpu-hal, x11rb | normal | all, cfg(not(target_arch = "wasm32")), cfg(target_os = "emscripten") | yes |
| libredox | 0.1.25 | crates.io | MIT | orbclient | normal | cfg(target_os = "redox") | yes |
| linux-raw-sys | 0.12.1 | crates.io | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | rustix | normal | cfg(all(any(target_os = "linux", target_os = "android"), any(rustix_use_libc, miri, not(all(target_os = "linux", any(target_endian = "little", any(target_arch = "s390x", target_arch = "powerpc")), any(target_arch = "arm", all(target_arch = "aarch64", target_pointer_width = "64"), target_arch = "riscv64", all(rustix_use_experimental_asm, target_arch = "powerpc"), all(rustix_use_experimental_asm, target_arch = "powerpc64"), all(rustix_use_experimental_asm, target_arch = "s390x"), all(rustix_use_experimental_asm, target_arch = "mips"), all(rustix_use_experimental_asm, target_arch = "mips32r6"), all(rustix_use_experimental_asm, target_arch = "mips64"), all(rustix_use_experimental_asm, target_arch = "mips64r6"), target_arch = "x86", all(target_arch = "x86_64", target_pointer_width = "64"))))))), cfg(all(not(rustix_use_libc), not(miri), target_os = "linux", any(target_endian = "little", any(target_arch = "s390x", target_arch = "powerpc")), any(target_arch = "arm", all(target_arch = "aarch64", target_pointer_width = "64"), target_arch = "riscv64", all(rustix_use_experimental_asm, target_arch = "powerpc"), all(rustix_use_experimental_asm, target_arch = "powerpc64"), all(rustix_use_experimental_asm, target_arch = "s390x"), all(rustix_use_experimental_asm, target_arch = "mips"), all(rustix_use_experimental_asm, target_arch = "mips32r6"), all(rustix_use_experimental_asm, target_arch = "mips64"), all(rustix_use_experimental_asm, target_arch = "mips64r6"), target_arch = "x86", all(target_arch = "x86_64", target_pointer_width = "64")))) | yes |
| linux-raw-sys | 0.4.15 | crates.io | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | rustix | normal | cfg(all(any(target_os = "android", target_os = "linux"), any(rustix_use_libc, miri, not(all(target_os = "linux", any(target_endian = "little", target_arch = "s390x"), any(target_arch = "arm", all(target_arch = "aarch64", target_pointer_width = "64"), target_arch = "riscv64", all(rustix_use_experimental_asm, target_arch = "powerpc64"), all(rustix_use_experimental_asm, target_arch = "s390x"), all(rustix_use_experimental_asm, target_arch = "mips"), all(rustix_use_experimental_asm, target_arch = "mips32r6"), all(rustix_use_experimental_asm, target_arch = "mips64"), all(rustix_use_experimental_asm, target_arch = "mips64r6"), target_arch = "x86", all(target_arch = "x86_64", target_pointer_width = "64"))))))), cfg(all(not(rustix_use_libc), not(miri), target_os = "linux", any(target_endian = "little", target_arch = "s390x"), any(target_arch = "arm", all(target_arch = "aarch64", target_pointer_width = "64"), target_arch = "riscv64", all(rustix_use_experimental_asm, target_arch = "powerpc64"), all(rustix_use_experimental_asm, target_arch = "s390x"), all(rustix_use_experimental_asm, target_arch = "mips"), all(rustix_use_experimental_asm, target_arch = "mips32r6"), all(rustix_use_experimental_asm, target_arch = "mips64"), all(rustix_use_experimental_asm, target_arch = "mips64r6"), target_arch = "x86", all(target_arch = "x86_64", target_pointer_width = "64")))) | yes |
| litemap | 0.8.3 | crates.io | Unicode-3.0 | icu_locale_core | normal | all | yes |
| litrs | 1.1.0 | crates.io | MIT OR Apache-2.0 | document-features | normal | all | yes |
| lock_api | 0.4.14 | crates.io | MIT OR Apache-2.0 | parking_lot | normal | all | yes |
| log | 0.4.35 | crates.io | MIT OR Apache-2.0 | android-activity, arboard, calloop, eframe, egui, egui-wgpu, egui-winit, egui_glow, epaint, gl_generator, iana-time-zone, jni, metal, naga, ndk, rfd, rustls, smithay-client-toolkit, tracing, ureq, ureq-proto, wayland-sys, webbrowser, wgpu, wgpu-core, wgpu-hal, wgpu-types, xkbcommon-dl, zopfli | normal | Windows, all, cfg(all(target_arch = "wasm32", target_os = "unknown")), cfg(all(unix, not(any(target_os = "macos", target_os = "android", target_os = "emscripten")))) | yes |
| malloc_buf | 0.0.6 | crates.io | MIT | objc | normal | all | yes |
| memchr | 2.8.4 | crates.io | Unlicense OR MIT | futures-util, quick-xml, serde_json, winnow, zip | normal | all | yes |
| memmap2 | 0.9.12 | crates.io | MIT OR Apache-2.0 | smithay-client-toolkit, winit | normal | all, cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))) | yes |
| memoffset | 0.9.1 | crates.io | MIT | egui_glow, uds_windows | normal | all | yes |
| metal | 0.31.0 | crates.io | MIT OR Apache-2.0 | wgpu-hal | normal | cfg(target_vendor = "apple") | yes |
| minisign-verify | 0.2.5 | crates.io | MIT | paritas-installer | normal | all | yes |
| miniz_oxide | 0.8.9 | crates.io | MIT OR Zlib OR Apache-2.0 | png | normal | all | yes |
| miniz_oxide | 0.9.1 | crates.io | MIT OR Zlib OR Apache-2.0 | flate2 | normal | all | yes |
| moxcms | 0.8.2 | crates.io | BSD-3-Clause OR Apache-2.0 | image | normal | all | yes |
| naga | 24.0.0 | crates.io | MIT OR Apache-2.0 | wgpu-core, wgpu-hal | normal | all | yes |
| ndk | 0.9.0 | crates.io | MIT OR Apache-2.0 | android-activity, winit | normal | all, cfg(target_os = "android") | yes |
| ndk-context | 0.1.1 | crates.io | MIT OR Apache-2.0 | android-activity, webbrowser | normal | all, cfg(target_os = "android") | yes |
| ndk-sys | 0.5.0+25.2.9519653 | crates.io | MIT OR Apache-2.0 | wgpu-hal | normal | cfg(target_os = "android") | yes |
| ndk-sys | 0.6.0+11769913 | crates.io | MIT OR Apache-2.0 | android-activity, ndk | normal | all | yes |
| nix | 0.32.0 | crates.io | MIT | zip | normal | cfg(any(target_os = "macos", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd", target_os = "dragonfly")) | yes |
| nohash-hasher | 0.2.0 | crates.io | Apache-2.0 OR MIT | egui, epaint | normal | all | yes |
| num-conv | 0.2.2 | crates.io | MIT OR Apache-2.0 | time, time-macros | normal | all | yes |
| num-traits | 0.2.19 | crates.io | MIT OR Apache-2.0 | image, moxcms, ordered-float | normal | all | yes |
| num_enum | 0.7.6 | crates.io | BSD-3-Clause OR MIT OR Apache-2.0 | android-activity, ndk | normal | all | yes |
| num_enum_derive | 0.7.6 | crates.io | BSD-3-Clause OR MIT OR Apache-2.0 | num_enum | normal | all | yes |
| objc | 0.2.7 | crates.io | MIT | metal, wgpu-hal | normal | all, cfg(target_vendor = "apple") | yes |
| objc-sys | 0.3.5 | crates.io | MIT | objc2 | normal | all | yes |
| objc2 | 0.5.3 | crates.io | MIT | block2, eframe, objc2-app-kit, objc2-cloud-kit, objc2-contacts, objc2-core-data, objc2-core-image, objc2-core-location, objc2-foundation, objc2-link-presentation, objc2-metal, objc2-quartz-core, objc2-symbols, objc2-ui-kit, objc2-uniform-type-identifiers, objc2-user-notifications, winit | normal | all, cfg(any(target_os = "ios", target_os = "macos")), cfg(any(target_os = "macos")) | yes |
| objc2 | 0.6.5 | crates.io | MIT | arboard, block2, dispatch2, glutin, objc2-app-kit, objc2-core-foundation, objc2-core-graphics, objc2-foundation, objc2-io-surface, rfd, webbrowser | normal | all, cfg(any(target_os = "ios", target_os = "tvos", target_os = "visionos")), cfg(any(target_os = "macos")), cfg(target_os = "macos") | yes |
| objc2-app-kit | 0.2.2 | crates.io | MIT | eframe, objc2-link-presentation, winit | normal | cfg(any(target_os = "macos")), cfg(target_os = "macos") | yes |
| objc2-app-kit | 0.3.2 | crates.io | Zlib OR Apache-2.0 OR MIT | arboard, glutin, rfd, webbrowser | normal | cfg(any(target_os = "macos")), cfg(target_os = "macos") | yes |
| objc2-cloud-kit | 0.2.2 | crates.io | MIT | objc2-ui-kit | normal | all | yes |
| objc2-contacts | 0.2.2 | crates.io | MIT | objc2-core-location | normal | cfg(not(target_os = "tvos")) | yes |
| objc2-core-data | 0.2.2 | crates.io | MIT | objc2-app-kit, objc2-ui-kit | normal | all, cfg(target_vendor = "apple") | yes |
| objc2-core-foundation | 0.3.2 | crates.io | Zlib OR Apache-2.0 OR MIT | arboard, glutin, objc2-app-kit, objc2-core-graphics, objc2-foundation, objc2-io-surface, rfd | normal | all, cfg(any(target_os = "macos")), cfg(target_os = "macos") | yes |
| objc2-core-graphics | 0.3.2 | crates.io | Zlib OR Apache-2.0 OR MIT | arboard, objc2-app-kit | normal | cfg(target_os = "macos"), cfg(target_vendor = "apple") | yes |
| objc2-core-image | 0.2.2 | crates.io | MIT | objc2-app-kit, objc2-ui-kit | normal | cfg(not(target_os = "watchos")), cfg(target_vendor = "apple") | yes |
| objc2-core-location | 0.2.2 | crates.io | MIT | objc2-cloud-kit, objc2-ui-kit, objc2-user-notifications | normal | all | yes |
| objc2-encode | 4.1.0 | crates.io | MIT | objc2 | normal | all | yes |
| objc2-foundation | 0.2.2 | crates.io | MIT | eframe, objc2-app-kit, objc2-cloud-kit, objc2-contacts, objc2-core-data, objc2-core-image, objc2-core-location, objc2-link-presentation, objc2-metal, objc2-quartz-core, objc2-symbols, objc2-ui-kit, objc2-uniform-type-identifiers, objc2-user-notifications, winit | normal | all, cfg(any(target_os = "macos")), cfg(target_os = "ios"), cfg(target_os = "macos") | yes |
| objc2-foundation | 0.3.2 | crates.io | MIT | arboard, glutin, objc2-app-kit, rfd, webbrowser | normal | all, cfg(any(target_os = "ios", target_os = "tvos", target_os = "visionos")), cfg(any(target_os = "macos")), cfg(target_os = "macos") | yes |
| objc2-io-surface | 0.3.2 | crates.io | Zlib OR Apache-2.0 OR MIT | objc2-core-graphics | normal | cfg(not(target_os = "watchos")) | yes |
| objc2-link-presentation | 0.2.2 | crates.io | MIT | objc2-ui-kit | normal | cfg(not(target_os = "watchos")) | yes |
| objc2-metal | 0.2.2 | crates.io | MIT | objc2-core-image, objc2-quartz-core | normal | all | yes |
| objc2-quartz-core | 0.2.2 | crates.io | MIT | objc2-app-kit, objc2-ui-kit | normal | cfg(not(target_os = "watchos")), cfg(target_vendor = "apple") | yes |
| objc2-symbols | 0.2.2 | crates.io | MIT | objc2-ui-kit | normal | all | yes |
| objc2-ui-kit | 0.2.2 | crates.io | MIT | winit | normal | cfg(target_os = "ios") | yes |
| objc2-uniform-type-identifiers | 0.2.2 | crates.io | MIT | objc2-ui-kit | normal | all | yes |
| objc2-user-notifications | 0.2.2 | crates.io | MIT | objc2-ui-kit | normal | all | yes |
| once_cell | 1.21.4 | crates.io | MIT OR Apache-2.0 | ahash, glutin, rustls, tempfile, wayland-sys, wgpu-core, wgpu-hal, x11-dl, x11rb, xkbcommon-dl | normal | all, cfg(not(all(target_arch = "arm", target_os = "none"))) | yes |
| orbclient | 0.3.55 | crates.io | MIT | winit | normal | cfg(target_os = "redox") | yes |
| ordered-float | 4.6.0 | crates.io | MIT | wgpu-hal | normal | all | yes |
| ordered-stream | 0.2.1 | crates.io | MIT OR Apache-2.0 | zbus | normal | all | yes |
| owned_ttf_parser | 0.25.3 | crates.io | Apache-2.0 | ab_glyph | normal | all | yes |
| parking | 2.2.1 | crates.io | Apache-2.0 OR MIT | async-io, event-listener, futures-lite | normal | all, cfg(not(target_family = "wasm")) | yes |
| parking_lot | 0.12.5 | crates.io | MIT OR Apache-2.0 | arboard, eframe, epaint, wgpu, wgpu-core, wgpu-hal | normal | all, cfg(all(unix, not(any(target_os = "macos", target_os = "android", target_os = "emscripten")))), cfg(target_arch = "wasm32") | yes |
| parking_lot_core | 0.9.12 | crates.io | MIT OR Apache-2.0 | parking_lot | normal | all | yes |
| password-hash | 0.5.0 | crates.io | MIT OR Apache-2.0 | argon2 | normal | all | yes |
| paste | 1.0.15 | crates.io | MIT OR Apache-2.0 | metal | normal | all | yes |
| percent-encoding | 2.3.2 | crates.io | MIT OR Apache-2.0 | arboard, eframe, form_urlencoded, ureq, url, winit | normal | all, cfg(all(unix, not(any(target_os = "macos", target_os = "android", target_os = "emscripten")))), cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))), cfg(target_arch = "wasm32") | yes |
| pin-project | 1.2.0 | crates.io | Apache-2.0 OR MIT | winit | normal | cfg(target_family = "wasm") | yes |
| pin-project-internal | 1.2.0 | crates.io | Apache-2.0 OR MIT | pin-project | normal | all | yes |
| pin-project-lite | 0.2.19 | crates.io | Apache-2.0 OR MIT | async-broadcast, async-channel, async-executor, async-lock, event-listener, event-listener-strategy, futures-lite, futures-util, ordered-stream, polling, tokio, tracing | normal | Windows, all | yes |
| piper | 0.2.5 | crates.io | MIT OR Apache-2.0 | blocking | normal | all | yes |
| pkg-config | 0.3.34 | crates.io | MIT OR Apache-2.0 | aws-lc-sys, khronos-egl, wayland-sys, x11-dl | build | Unix, all | build |
| plain | 0.2.3 | crates.io | MIT/Apache-2.0 | libredox | normal | all | yes |
| plist | 1.11.0 | crates.io | MIT | paritas-installer | normal | cfg(target_os = "macos") | yes |
| png | 0.18.1 | crates.io | MIT OR Apache-2.0 | image | normal | all | yes |
| polling | 3.12.0 | crates.io | Apache-2.0 OR MIT | async-io, calloop | normal | all | yes |
| pollster | 0.4.0 | crates.io | Apache-2.0/MIT | rfd | normal | cfg(any(target_os = "linux", target_os = "freebsd", target_os = "dragonfly", target_os = "netbsd", target_os = "openbsd")) | yes |
| potential_utf | 0.1.6 | crates.io | Unicode-3.0 | icu_collections | normal | all | yes |
| powerfmt | 0.2.1 | crates.io | MIT OR Apache-2.0 | time | normal | all | yes |
| ppv-lite86 | 0.2.21 | crates.io | MIT OR Apache-2.0 | rand_chacha | normal | all | yes |
| proc-macro-crate | 3.5.0 | crates.io | MIT OR Apache-2.0 | num_enum_derive, zbus_macros, zvariant_derive | normal | all | yes |
| proc-macro2 | 1.0.107 | crates.io | MIT OR Apache-2.0 | async-recursion, async-trait, bytemuck_derive, displaydoc, enumflags2_derive, foreign-types-macros, futures-macro, jni-macros, num_enum_derive, pin-project-internal, quote, serde_derive, serde_repr, strum_macros, syn, synstructure, thiserror-impl, tracing-attributes, wasm-bindgen-macro-support, wayland-scanner, windows-implement, windows-interface, yoke-derive, zbus_macros, zerocopy-derive, zerofrom-derive, zeroize_derive, zerovec-derive, zvariant_derive, zvariant_utils | normal | all | yes |
| profiling | 1.0.18 | crates.io | MIT OR Apache-2.0 | eframe, egui, egui-wgpu, egui-winit, egui_glow, epaint, wgpu, wgpu-core, wgpu-hal | normal | all | yes |
| pxfm | 0.2.2 | crates.io | BSD-3-Clause OR Apache-2.0 | moxcms | normal | all | yes |
| quick-error | 2.0.1 | crates.io | MIT/Apache-2.0 | tiff | normal | all | yes |
| quick-xml | 0.41.0 | crates.io | MIT | wayland-scanner | normal | all | yes |
| quick-xml | 0.42.0 | crates.io | MIT | plist | normal | all | yes |
| quote | 1.0.47 | crates.io | MIT OR Apache-2.0 | async-recursion, async-trait, bytemuck_derive, displaydoc, enumflags2_derive, foreign-types-macros, futures-macro, jni-macros, jni-sys-macros, num_enum_derive, pin-project-internal, serde_derive, serde_repr, strum_macros, syn, synstructure, thiserror-impl, tracing-attributes, wasm-bindgen-macro, wasm-bindgen-macro-support, wayland-scanner, windows-implement, windows-interface, yoke-derive, zbus_macros, zerocopy-derive, zerofrom-derive, zeroize_derive, zerovec-derive, zvariant_derive, zvariant_utils | normal | all | yes |
| r-efi | 5.3.0 | crates.io | MIT OR Apache-2.0 OR LGPL-2.1-or-later | getrandom | normal | cfg(all(target_os = "uefi", getrandom_backend = "efi_rng")) | yes |
| r-efi | 7.2.0 | crates.io | MIT OR Apache-2.0 OR LGPL-2.1-or-later | getrandom | normal | cfg(all(target_os = "uefi", getrandom_backend = "efi_rng")) | yes |
| rand | 0.8.8 | crates.io | MIT OR Apache-2.0 | sha-crypt | normal | all | yes |
| rand | 0.9.5 | crates.io | MIT OR Apache-2.0 | ashpd | normal | all | yes |
| rand_chacha | 0.3.1 | crates.io | MIT OR Apache-2.0 | rand | normal | all | yes |
| rand_chacha | 0.9.0 | crates.io | MIT OR Apache-2.0 | rand | normal | all | yes |
| rand_core | 0.6.4 | crates.io | MIT OR Apache-2.0 | password-hash, rand, rand_chacha | normal | all | yes |
| rand_core | 0.9.5 | crates.io | MIT OR Apache-2.0 | rand, rand_chacha | normal | all | yes |
| raw-window-handle | 0.6.2 | crates.io | MIT OR Apache-2.0 OR Zlib | ashpd, eframe, egui-winit, glutin, glutin-winit, ndk, rfd, wgpu, wgpu-core, wgpu-hal, winit | normal | all | yes |
| redox_syscall | 0.4.1 | crates.io | MIT | winit | normal | cfg(target_os = "redox") | yes |
| redox_syscall | 0.5.18 | crates.io | MIT | parking_lot_core | normal | cfg(target_os = "redox") | yes |
| redox_syscall | 0.9.5 | crates.io | MIT | libredox | normal | all | yes |
| renderdoc-sys | 1.1.0 | crates.io | MIT OR Apache-2.0 | wgpu-hal | normal | cfg(not(target_arch = "wasm32")) | yes |
| rfd | 0.15.4 | crates.io | MIT | paritas-installer | normal | all | yes |
| ring | 0.17.14 | crates.io | Apache-2.0 AND ISC | rustls-webpki | normal | all | yes |
| rustc-hash | 1.1.0 | crates.io | Apache-2.0/MIT | naga, wgpu-core, wgpu-hal | normal | all | yes |
| rustc-hash | 2.1.5 | crates.io | Apache-2.0 OR MIT | type-map | normal | all | yes |
| rustc_version | 0.4.1 | crates.io | MIT OR Apache-2.0 | jni-macros | build | all | build |
| rustix | 0.38.44 | crates.io | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | calloop, calloop-wayland-source, smithay-client-toolkit, winit | normal | all, cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))) | yes |
| rustix | 1.1.6 | crates.io | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | async-io, async-process, async-signal, calloop, calloop-wayland-source, gethostname, polling, smithay-client-toolkit, tempfile, wayland-backend, wayland-client, wayland-cursor, x11rb, zbus | normal | Unix, all, cfg(any(unix, target_os = "fuchsia", target_os = "vxworks")), cfg(any(unix, target_os = "wasi")), cfg(not(windows)) | yes |
| rustls | 0.23.49 | crates.io | Apache-2.0 OR ISC OR MIT | ureq | normal | all | yes |
| rustls-pki-types | 1.16.0 | crates.io | MIT OR Apache-2.0 | rustls, rustls-webpki, ureq, webpki-roots | normal | all | yes |
| rustls-webpki | 0.103.17 | crates.io | ISC | rustls | normal | all | yes |
| rustversion | 1.0.23 | crates.io | MIT OR Apache-2.0 | constant_time_eq, num_enum, strum_macros, wasm-bindgen | build, normal | all | yes |
| scoped-tls | 1.0.1 | crates.io | MIT/Apache-2.0 | wayland-backend | normal | all | yes |
| scopeguard | 1.2.0 | crates.io | MIT OR Apache-2.0 | lock_api | normal | all | yes |
| semver | 1.0.28 | crates.io | MIT OR Apache-2.0 | rustc_version | normal | all | build |
| serde | 1.0.230 | crates.io | MIT OR Apache-2.0 | ahash, ashpd, enumflags2, paritas-installer, plist, serde_json, smol_str, url, zbus, zbus_names, zcheapstr, zvariant, zvariant_utils | normal | all, cfg(any()) | yes |
| serde_core | 1.0.230 | crates.io | MIT OR Apache-2.0 | bitflags, serde, serde_json, serde_spanned, time, toml, toml_datetime, uuid | normal | all | yes |
| serde_derive | 1.0.230 | crates.io | MIT OR Apache-2.0 | serde, serde_core, url | normal | all, cfg(any()) | yes |
| serde_json | 1.0.157 | crates.io | MIT OR Apache-2.0 | paritas-installer | normal | all | yes |
| serde_repr | 0.1.21 | crates.io | MIT OR Apache-2.0 | ashpd, zbus | normal | all | yes |
| serde_spanned | 1.1.3 | crates.io | MIT OR Apache-2.0 | toml | normal | all | build |
| sha-crypt | 0.5.0 | crates.io | MIT OR Apache-2.0 | paritas-installer | normal | all | yes |
| sha2 | 0.10.9 | crates.io | MIT OR Apache-2.0 | paritas-installer, sha-crypt | normal | all | yes |
| shlex | 2.0.1 | crates.io | MIT OR Apache-2.0 | cc | normal | all | build |
| signal-hook-registry | 1.4.9 | crates.io | MIT OR Apache-2.0 | async-signal | normal | Unix | yes |
| simd-adler32 | 0.3.10 | crates.io | MIT | fdeflate, miniz_oxide, zopfli | normal | all | yes |
| simd_cesu8 | 1.2.1 | crates.io | Apache-2.0 OR MIT | jni, jni-macros | normal | all | yes |
| simdutf8 | 0.1.5 | crates.io | MIT OR Apache-2.0 | simd_cesu8 | normal | all | yes |
| slab | 0.4.12 | crates.io | MIT | async-executor, async-io, async-signal, calloop, futures-util | normal | Windows, all | yes |
| slotmap | 1.1.1 | crates.io | Zlib | glow | normal | cfg(target_arch = "wasm32") | yes |
| smallvec | 1.16.7 | crates.io | MIT OR Apache-2.0 | icu_normalizer, idna, parking_lot_core, wayland-backend, wgpu, wgpu-core, wgpu-hal | normal | all, cfg(not(target_arch = "wasm32")) | yes |
| smithay-client-toolkit | 0.19.2 | crates.io | MIT | winit | normal | cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))) | yes |
| smithay-client-toolkit | 0.20.0 | crates.io | MIT | smithay-clipboard | normal | all | yes |
| smithay-clipboard | 0.7.3 | crates.io | MIT | egui-winit | normal | cfg(any(target_os = "linux", target_os = "dragonfly", target_os = "freebsd", target_os = "netbsd", target_os = "openbsd")) | yes |
| smol_str | 0.2.2 | crates.io | MIT OR Apache-2.0 | winit | normal | all | yes |
| spirv | 0.3.0+sdk-1.3.268.0 | crates.io | Apache-2.0 | naga | normal | all | yes |
| stable_deref_trait | 1.2.1 | crates.io | MIT OR Apache-2.0 | yoke | normal | all | yes |
| static_assertions | 1.1.0 | crates.io | MIT OR Apache-2.0 | eframe, wgpu | normal | all | yes |
| strum | 0.26.3 | crates.io | MIT | naga | normal | all | yes |
| strum_macros | 0.26.4 | crates.io | MIT | strum | normal | all | yes |
| subtle | 2.6.1 | crates.io | BSD-3-Clause | digest, password-hash, rustls, sha-crypt | normal | all | yes |
| syn | 2.0.119 | crates.io | MIT OR Apache-2.0 | enumflags2_derive, jni-sys-macros, num_enum_derive, strum_macros, thiserror-impl, windows-implement, windows-interface, zerocopy-derive, zeroize_derive | normal | all | yes |
| syn | 3.0.10 | crates.io | MIT OR Apache-2.0 | async-recursion, async-trait, bytemuck_derive, displaydoc, foreign-types-macros, futures-macro, jni-macros, pin-project-internal, serde_derive, serde_repr, synstructure, thiserror-impl, tracing-attributes, wasm-bindgen-macro-support, yoke-derive, zbus_macros, zerofrom-derive, zerovec-derive, zvariant_derive, zvariant_utils | normal | all | yes |
| synstructure | 0.14.0 | crates.io | MIT | yoke-derive, zerofrom-derive | normal | all | yes |
| tar | 0.4.47 | crates.io | MIT OR Apache-2.0 | paritas-installer | normal | all | yes |
| tempfile | 3.27.0 | crates.io | MIT OR Apache-2.0 | uds_windows | normal | Windows | no |
| termcolor | 1.4.1 | crates.io | Unlicense OR MIT | codespan-reporting, naga | normal | all | yes |
| thiserror | 1.0.69 | crates.io | MIT OR Apache-2.0 | calloop, egui-wgpu, ndk, smithay-client-toolkit | normal | all | yes |
| thiserror | 2.0.21 | crates.io | MIT OR Apache-2.0 | android-activity, jni, naga, smithay-client-toolkit, wgpu-core, wgpu-hal | normal | all | yes |
| thiserror-impl | 1.0.69 | crates.io | MIT OR Apache-2.0 | thiserror | normal | all | yes |
| thiserror-impl | 2.0.21 | crates.io | MIT OR Apache-2.0 | thiserror | normal | all | yes |
| tiff | 0.11.3 | crates.io | MIT | image | normal | all | yes |
| time | 0.3.55 | crates.io | MIT OR Apache-2.0 | plist | normal | all | yes |
| time-core | 0.1.9 | crates.io | MIT OR Apache-2.0 | time, time-macros | normal | all | yes |
| time-macros | 0.2.32 | crates.io | MIT OR Apache-2.0 | time | normal | all | yes |
| tinystr | 0.8.5 | crates.io | Unicode-3.0 | icu_locale_core | normal | all | yes |
| tokio | 1.55.0 | crates.io | MIT | wasm-bindgen-futures | normal | cfg(all(target_os = "emscripten", wasm_bindgen_unstable_tokio)) | yes |
| toml | 1.2.3+spec-1.1.0 | crates.io | MIT OR Apache-2.0 | winresource | normal | all | build |
| toml_datetime | 1.1.3+spec-1.1.0 | crates.io | MIT OR Apache-2.0 | toml, toml_edit | normal | all | yes |
| toml_edit | 0.25.22+spec-1.1.0 | crates.io | MIT OR Apache-2.0 | proc-macro-crate | normal | all | yes |
| toml_parser | 1.1.7+spec-1.1.0 | crates.io | MIT OR Apache-2.0 | toml, toml_edit | normal | all | yes |
| toml_writer | 1.2.0+spec-1.1.0 | crates.io | MIT OR Apache-2.0 | toml | normal | all | build |
| tracing | 0.1.45 | crates.io | MIT | calloop, winit, zbus | normal | all | yes |
| tracing-attributes | 0.1.32 | crates.io | MIT | tracing | normal | all | yes |
| tracing-core | 0.1.37 | crates.io | MIT | tracing | normal | all | yes |
| ttf-parser | 0.25.1 | crates.io | MIT OR Apache-2.0 | owned_ttf_parser | normal | all | yes |
| type-map | 0.5.1 | crates.io | MIT/Apache-2.0 | egui-wgpu | normal | all | yes |
| typed-path | 0.13.0 | crates.io | MIT OR Apache-2.0 | zip | normal | all | yes |
| typenum | 1.20.1 | crates.io | MIT OR Apache-2.0 | crypto-common, generic-array | normal | all | yes |
| uds_windows | 1.2.1 | crates.io | MIT | zbus | normal | Windows | no |
| unicode-ident | 1.0.27 | crates.io | (MIT OR Apache-2.0) AND Unicode-3.0 | proc-macro2, syn, wasm-bindgen-shared | normal | all | yes |
| unicode-segmentation | 1.14.0 | crates.io | MIT OR Apache-2.0 | winit | normal | cfg(target_os = "windows") | yes |
| unicode-width | 0.1.14 | crates.io | MIT OR Apache-2.0 | codespan-reporting | normal | all | yes |
| unicode-xid | 0.2.6 | crates.io | MIT OR Apache-2.0 | naga | normal | all | yes |
| untrusted | 0.9.0 | crates.io | ISC | ring, rustls-webpki | normal | all | yes |
| ureq | 3.6.0 | crates.io | MIT OR Apache-2.0 | paritas-installer | normal | all | yes |
| ureq-proto | 0.7.2 | crates.io | MIT OR Apache-2.0 | ureq | normal | all | yes |
| url | 2.5.9 | crates.io | MIT OR Apache-2.0 | ashpd, webbrowser, zvariant | normal | all | yes |
| urlencoding | 2.1.3 | crates.io | MIT | rfd | normal | cfg(any(target_os = "linux", target_os = "freebsd", target_os = "dragonfly", target_os = "netbsd", target_os = "openbsd")) | yes |
| utf8-zero | 0.8.1 | crates.io | MIT OR Apache-2.0 | ureq | normal | all | yes |
| utf8_iter | 1.1.0 | crates.io | Apache-2.0 OR MIT | icu_collections, idna | normal | all | yes |
| utf_types | 1.0.0 | crates.io | Apache-2.0 OR MIT | utf8_iter | normal | all | yes |
| uuid | 1.29.3 | crates.io | Apache-2.0 OR MIT | zbus | normal | all | yes |
| version_check | 0.9.5 | crates.io | MIT/Apache-2.0 | ahash, generic-array, slotmap, winresource | build, normal | all | build |
| wasi | 0.11.1+wasi-snapshot-preview1 | crates.io | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | getrandom | normal | cfg(target_os = "wasi") | yes |
| wasip2 | 1.0.4+wasi-0.2.12 | crates.io | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | getrandom | normal | cfg(all(target_arch = "wasm32", target_os = "wasi", target_env = "p2")) | yes |
| wasm-bindgen | 0.2.130 | crates.io | MIT OR Apache-2.0 | eframe, egui_glow, getrandom, glow, iana-time-zone, js-sys, rfd, uuid, wasm-bindgen-futures, web-sys, web-time, wgpu, wgpu-hal, winit | normal | all, cfg(all(target_arch = "wasm32", not(target_os = "emscripten"))), cfg(all(target_arch = "wasm32", target_os = "unknown")), cfg(all(target_family = "wasm", any(target_os = "unknown", target_os = "none"))), cfg(all(target_family = "wasm", target_os = "unknown")), cfg(target_arch = "wasm32"), cfg(target_family = "wasm") | yes |
| wasm-bindgen-futures | 0.4.80 | crates.io | MIT OR Apache-2.0 | eframe, rfd, wgpu, winit | normal | cfg(target_arch = "wasm32"), cfg(target_family = "wasm") | yes |
| wasm-bindgen-macro | 0.2.130 | crates.io | MIT OR Apache-2.0 | wasm-bindgen | normal | all | yes |
| wasm-bindgen-macro-support | 0.2.130 | crates.io | MIT OR Apache-2.0 | wasm-bindgen-macro | normal | all | yes |
| wasm-bindgen-shared | 0.2.130 | crates.io | MIT OR Apache-2.0 | wasm-bindgen, wasm-bindgen-macro-support | normal | all | yes |
| wayland-backend | 0.3.17 | crates.io | MIT | ashpd, calloop-wayland-source, smithay-client-toolkit, smithay-clipboard, wayland-client, wayland-csd-frame, wayland-protocols, wayland-protocols-experimental, wayland-protocols-misc, wayland-protocols-plasma, wayland-protocols-wlr, winit | normal | all, cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))) | yes |
| wayland-client | 0.31.15 | crates.io | MIT | ashpd, calloop-wayland-source, smithay-client-toolkit, wayland-cursor, wayland-protocols, wayland-protocols-experimental, wayland-protocols-misc, wayland-protocols-plasma, wayland-protocols-wlr, winit | normal | all, cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))) | yes |
| wayland-csd-frame | 0.3.0 | crates.io | MIT | smithay-client-toolkit | normal | all | yes |
| wayland-cursor | 0.31.14 | crates.io | MIT | smithay-client-toolkit | normal | all | yes |
| wayland-protocols | 0.32.13 | crates.io | MIT | ashpd, smithay-client-toolkit, wayland-protocols-experimental, wayland-protocols-misc, wayland-protocols-plasma, wayland-protocols-wlr, winit | normal | all, cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))) | yes |
| wayland-protocols-experimental | 20250721.0.1 | crates.io | MIT | smithay-client-toolkit | normal | all | yes |
| wayland-protocols-misc | 0.3.12 | crates.io | MIT | smithay-client-toolkit | normal | all | yes |
| wayland-protocols-plasma | 0.3.12 | crates.io | MIT | winit | normal | cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))) | yes |
| wayland-protocols-wlr | 0.3.12 | crates.io | MIT | smithay-client-toolkit | normal | all | yes |
| wayland-scanner | 0.31.11 | crates.io | MIT | smithay-client-toolkit, wayland-client, wayland-protocols, wayland-protocols-experimental, wayland-protocols-misc, wayland-protocols-plasma, wayland-protocols-wlr | normal | all | yes |
| wayland-sys | 0.31.11 | crates.io | MIT | glutin, wayland-backend | normal | all, cfg(any(target_os = "linux", target_os = "freebsd", target_os = "dragonfly", target_os = "netbsd", target_os = "openbsd")) | yes |
| web-sys | 0.3.107 | crates.io | MIT OR Apache-2.0 | eframe, egui_glow, glow, rfd, webbrowser, wgpu, wgpu-hal, wgpu-types, winit | normal | cfg(all(target_arch = "wasm32", not(target_os = "emscripten"))), cfg(target_arch = "wasm32"), cfg(target_family = "wasm") | yes |
| web-time | 1.1.0 | crates.io | MIT OR Apache-2.0 | eframe, egui-wgpu, egui-winit, winit | normal | all, cfg(target_family = "wasm") | yes |
| webbrowser | 1.2.8 | crates.io | MIT OR Apache-2.0 | egui-winit | normal | all | yes |
| webpki-roots | 1.0.12 | crates.io | CDLA-Permissive-2.0 | ureq | normal | all | yes |
| weezl | 0.1.12 | crates.io | MIT OR Apache-2.0 | tiff | normal | all | yes |
| wgpu | 24.0.5 | crates.io | MIT OR Apache-2.0 | egui-wgpu | normal | all | yes |
| wgpu-core | 24.0.5 | crates.io | MIT OR Apache-2.0 | wgpu | normal | Windows, all, cfg(all(unix, not(target_vendor = "apple"))), cfg(any(not(target_arch = "wasm32"), target_os = "emscripten")), cfg(any(windows, all(unix, not(target_os = "emscripten"), not(target_vendor = "apple")))), cfg(not(target_arch = "wasm32")), cfg(target_vendor = "apple") | yes |
| wgpu-hal | 24.0.4 | crates.io | MIT OR Apache-2.0 | wgpu, wgpu-core | normal | Windows, all, cfg(all(not(target_arch = "wasm32"), unix, not(target_vendor = "apple"))), cfg(any(not(target_arch = "wasm32"), target_os = "emscripten")) | yes |
| wgpu-types | 24.0.0 | crates.io | MIT OR Apache-2.0 | wgpu, wgpu-core, wgpu-hal | normal | all | yes |
| winapi | 0.3.9 | crates.io | MIT/Apache-2.0 | eframe | normal | cfg(any(target_os = "windows")) | yes |
| winapi-i686-pc-windows-gnu | 0.4.0 | crates.io | MIT/Apache-2.0 | winapi | normal | i686-pc-windows-gnu | yes |
| winapi-util | 0.1.11 | crates.io | Unlicense OR MIT | termcolor | normal | Windows | no |
| winapi-x86_64-pc-windows-gnu | 0.4.0 | crates.io | MIT/Apache-2.0 | winapi | normal | x86_64-pc-windows-gnu | yes |
| windows | 0.58.0 | crates.io | MIT OR Apache-2.0 | wgpu-hal | normal | Windows | no |
| windows-core | 0.58.0 | crates.io | MIT OR Apache-2.0 | windows | normal | all | no |
| windows-core | 0.62.2 | crates.io | MIT OR Apache-2.0 | iana-time-zone | normal | cfg(target_os = "windows") | yes |
| windows-implement | 0.58.0 | crates.io | MIT OR Apache-2.0 | windows-core | normal | all | no |
| windows-implement | 0.60.2 | crates.io | MIT OR Apache-2.0 | windows-core | normal | all | yes |
| windows-interface | 0.58.0 | crates.io | MIT OR Apache-2.0 | windows-core | normal | all | no |
| windows-interface | 0.59.3 | crates.io | MIT OR Apache-2.0 | windows-core | normal | all | yes |
| windows-link | 0.100.0 | crates.io | MIT OR Apache-2.0 | jni | normal | Windows | no |
| windows-link | 0.101.0 | crates.io | MIT OR Apache-2.0 | windows-sys | normal | all | no |
| windows-link | 0.2.1 | crates.io | MIT OR Apache-2.0 | gethostname, libloading, parking_lot_core, windows-core, windows-result, windows-strings, windows-sys | normal | Windows, all | yes |
| windows-result | 0.2.0 | crates.io | MIT OR Apache-2.0 | windows-core, windows-strings | normal | all | no |
| windows-result | 0.4.1 | crates.io | MIT OR Apache-2.0 | windows-core | normal | all | yes |
| windows-strings | 0.1.0 | crates.io | MIT OR Apache-2.0 | windows-core | normal | all | no |
| windows-strings | 0.5.1 | crates.io | MIT OR Apache-2.0 | windows-core | normal | all | yes |
| windows-sys | 0.101.0 | crates.io | MIT OR Apache-2.0 | async-io, async-signal, polling, zip | normal | Windows | no |
| windows-sys | 0.52.0 | crates.io | MIT OR Apache-2.0 | glutin, glutin_egl_sys, ring, winit | normal | Windows, cfg(all(all(target_arch = "aarch64", target_endian = "little"), target_os = "windows")), cfg(target_os = "windows") | yes |
| windows-sys | 0.59.0 | crates.io | MIT OR Apache-2.0 | eframe, paritas-installer, rfd, rustix | normal | Windows, cfg(any(target_os = "windows")), cfg(target_os = "windows") | yes |
| windows-sys | 0.61.2 | crates.io | MIT OR Apache-2.0 | arboard, errno, rustix, tempfile, uds_windows, winapi-util, zbus | normal | Windows | no |
| windows-targets | 0.52.6 | crates.io | MIT OR Apache-2.0 | windows, windows-core, windows-result, windows-strings, windows-sys | normal | all | yes |
| windows_aarch64_gnullvm | 0.52.6 | crates.io | MIT OR Apache-2.0 | windows-targets | normal | aarch64-pc-windows-gnullvm | yes |
| windows_aarch64_msvc | 0.52.6 | crates.io | MIT OR Apache-2.0 | windows-targets | normal | cfg(all(target_arch = "aarch64", target_env = "msvc", not(windows_raw_dylib))) | yes |
| windows_i686_gnu | 0.52.6 | crates.io | MIT OR Apache-2.0 | windows-targets | normal | cfg(all(target_arch = "x86", target_env = "gnu", not(target_abi = "llvm"), not(windows_raw_dylib))) | yes |
| windows_i686_gnullvm | 0.52.6 | crates.io | MIT OR Apache-2.0 | windows-targets | normal | i686-pc-windows-gnullvm | yes |
| windows_i686_msvc | 0.52.6 | crates.io | MIT OR Apache-2.0 | windows-targets | normal | cfg(all(target_arch = "x86", target_env = "msvc", not(windows_raw_dylib))) | yes |
| windows_x86_64_gnu | 0.52.6 | crates.io | MIT OR Apache-2.0 | windows-targets | normal | cfg(all(target_arch = "x86_64", target_env = "gnu", not(target_abi = "llvm"), not(windows_raw_dylib))) | yes |
| windows_x86_64_gnullvm | 0.52.6 | crates.io | MIT OR Apache-2.0 | windows-targets | normal | x86_64-pc-windows-gnullvm | yes |
| windows_x86_64_msvc | 0.52.6 | crates.io | MIT OR Apache-2.0 | windows-targets | normal | cfg(all(any(target_arch = "x86_64", target_arch = "arm64ec"), target_env = "msvc", not(windows_raw_dylib))) | yes |
| winit | 0.30.13 | crates.io | Apache-2.0 | eframe, egui-wgpu, egui-winit, egui_glow, glutin-winit | normal | all, cfg(not(target_arch = "wasm32")) | yes |
| winnow | 1.0.5 | crates.io | MIT | toml, toml_edit, toml_parser, zbus, zbus_names, zvariant, zvariant_utils | normal | all | yes |
| winresource | 0.1.34 | crates.io | MIT | paritas-installer | build | all | build |
| wit-bindgen | 0.57.1 | crates.io | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | wasip2 | normal | all | yes |
| writeable | 0.6.4 | crates.io | Unicode-3.0 | icu_locale_core, icu_provider | normal | all | yes |
| x11-dl | 2.21.0 | crates.io | MIT | glutin, glutin_glx_sys, winit | normal | cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))), cfg(any(target_os = "linux", target_os = "freebsd", target_os = "dragonfly", target_os = "netbsd", target_os = "openbsd")) | yes |
| x11rb | 0.13.2 | crates.io | MIT OR Apache-2.0 | arboard, winit | normal | cfg(all(unix, not(any(target_os = "macos", target_os = "android", target_os = "emscripten")))), cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))) | yes |
| x11rb-protocol | 0.13.2 | crates.io | MIT OR Apache-2.0 | x11rb | normal | all | yes |
| xcursor | 0.3.12 | crates.io | MIT | wayland-cursor | normal | all | yes |
| xkbcommon-dl | 0.4.2 | crates.io | MIT | winit | normal | cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))) | yes |
| xkeysym | 0.2.1 | crates.io | MIT OR Apache-2.0 OR Zlib | smithay-client-toolkit, xkbcommon-dl | normal | all | yes |
| xml-rs | 0.8.29 | crates.io | MIT | gl_generator | normal | all | build |
| yoke | 0.8.4 | crates.io | Unicode-3.0 | icu_collections, icu_provider, zerotrie, zerovec | normal | all | yes |
| yoke-derive | 0.8.4 | crates.io | Unicode-3.0 | yoke | normal | all | yes |
| zbus | 5.19.1 | crates.io | MIT | ashpd | normal | all | yes |
| zbus_macros | 5.19.1 | crates.io | MIT | zbus | normal | all | yes |
| zbus_names | 4.3.5 | crates.io | MIT | zbus, zbus_macros | normal | all | yes |
| zcheapstr | 1.4.0 | crates.io | MIT | zvariant | normal | all | yes |
| zerocopy | 0.8.66 | crates.io | BSD-2-Clause OR Apache-2.0 OR MIT | ahash, half, ppv-lite86 | normal | all | yes |
| zerocopy-derive | 0.8.66 | crates.io | BSD-2-Clause OR Apache-2.0 OR MIT | zerocopy | normal | all, cfg(any()) | yes |
| zerofrom | 0.1.8 | crates.io | Unicode-3.0 | icu_collections, icu_provider, yoke, zerotrie, zerovec | normal | all | yes |
| zerofrom-derive | 0.1.8 | crates.io | Unicode-3.0 | zerofrom | normal | all | yes |
| zeroize | 1.9.2 | crates.io | Apache-2.0 OR MIT | aws-lc-rs, rustls, rustls-pki-types, zip | normal | all | yes |
| zeroize_derive | 1.5.0 | crates.io | Apache-2.0 OR MIT | zeroize | normal | all | yes |
| zerotrie | 0.2.5 | crates.io | Unicode-3.0 | icu_properties, icu_provider | normal | all | yes |
| zerovec | 0.11.9 | crates.io | Unicode-3.0 | icu_collections, icu_locale_core, icu_normalizer, icu_properties, icu_provider, potential_utf, tinystr | normal | all | yes |
| zerovec-derive | 0.11.7 | crates.io | Unicode-3.0 | zerovec | normal | all | yes |
| zip | 9.10.1 | crates.io | MIT | paritas-installer | normal | all | yes |
| zlib-rs | 0.6.10 | crates.io | Zlib | flate2 | normal | all | yes |
| zmij | 1.0.23 | crates.io | MIT | serde_json | normal | all | yes |
| zopfli | 0.8.4 | crates.io | Apache-2.0 | zip | normal | all | yes |
| zune-core | 0.5.5 | crates.io | MIT OR Apache-2.0 OR Zlib | zune-jpeg | normal | all | yes |
| zune-jpeg | 0.5.17 | crates.io | MIT OR Apache-2.0 OR Zlib | tiff | normal | all | yes |
| zvariant | 5.15.1 | crates.io | MIT | zbus, zbus_macros, zbus_names | normal | all | yes |
| zvariant_derive | 5.15.1 | crates.io | MIT | zvariant | normal | all | yes |
| zvariant_utils | 4.2.0 | crates.io | MIT | zbus_macros, zvariant, zvariant_derive | normal | all | yes |

### Tree as shipped (x86_64-unknown-linux-gnu)

`(*)` marks a crate whose own dependencies are shown above already.

```text
paritas-installer v0.1.0-rc.3
|-- argon2 v0.5.3
|   |-- base64ct v1.8.3
|   |-- blake2 v0.10.6
|   |   `-- digest v0.10.7
|   |       |-- block-buffer v0.10.4
|   |       |   `-- generic-array v0.14.7
|   |       |       `-- typenum v1.20.1
|   |       |       [build-dependencies]
|   |       |       `-- version_check v0.9.5
|   |       |-- crypto-common v0.1.7
|   |       |   |-- generic-array v0.14.7 (*)
|   |       |   `-- typenum v1.20.1
|   |       `-- subtle v2.6.1
|   |-- cpufeatures v0.2.17
|   `-- password-hash v0.5.0
|       |-- base64ct v1.8.3
|       |-- rand_core v0.6.4
|       |   `-- getrandom v0.2.17
|       |       |-- cfg-if v1.0.5
|       |       `-- libc v0.2.192
|       `-- subtle v2.6.1
|-- crc32fast v1.5.6
|   `-- cfg-if v1.0.5
|-- eframe v0.31.1
|   |-- ahash v0.8.17
|   |   |-- cfg-if v1.0.5
|   |   |-- getrandom v0.4.4
|   |   |   |-- cfg-if v1.0.5
|   |   |   `-- libc v0.2.192
|   |   |-- once_cell v1.21.4
|   |   `-- zerocopy v0.8.66
|   |   [build-dependencies]
|   |   `-- version_check v0.9.5
|   |-- document-features v0.2.12 (proc-macro)
|   |   `-- litrs v1.1.0
|   |-- egui v0.31.1
|   |   |-- ahash v0.8.17 (*)
|   |   |-- bitflags v2.13.2
|   |   |-- emath v0.31.1
|   |   |   `-- bytemuck v1.25.2
|   |   |       `-- bytemuck_derive v1.12.1 (proc-macro)
|   |   |           |-- proc-macro2 v1.0.107
|   |   |           |   `-- unicode-ident v1.0.27
|   |   |           |-- quote v1.0.47
|   |   |           |   `-- proc-macro2 v1.0.107 (*)
|   |   |           `-- syn v3.0.10
|   |   |               |-- proc-macro2 v1.0.107 (*)
|   |   |               |-- quote v1.0.47 (*)
|   |   |               `-- unicode-ident v1.0.27
|   |   |-- epaint v0.31.1
|   |   |   |-- ab_glyph v0.2.33
|   |   |   |   |-- ab_glyph_rasterizer v0.1.10
|   |   |   |   `-- owned_ttf_parser v0.25.3
|   |   |   |       `-- ttf-parser v0.25.1
|   |   |   |-- ahash v0.8.17 (*)
|   |   |   |-- bytemuck v1.25.2 (*)
|   |   |   |-- ecolor v0.31.1
|   |   |   |   |-- bytemuck v1.25.2 (*)
|   |   |   |   `-- emath v0.31.1 (*)
|   |   |   |-- emath v0.31.1 (*)
|   |   |   |-- epaint_default_fonts v0.31.1
|   |   |   |-- log v0.4.35
|   |   |   |-- nohash-hasher v0.2.0
|   |   |   |-- parking_lot v0.12.5
|   |   |   |   |-- lock_api v0.4.14
|   |   |   |   |   `-- scopeguard v1.2.0
|   |   |   |   `-- parking_lot_core v0.9.12
|   |   |   |       |-- cfg-if v1.0.5
|   |   |   |       |-- libc v0.2.192
|   |   |   |       `-- smallvec v1.16.7
|   |   |   `-- profiling v1.0.18
|   |   |-- log v0.4.35
|   |   |-- nohash-hasher v0.2.0
|   |   `-- profiling v1.0.18
|   |-- egui-winit v0.31.1
|   |   |-- ahash v0.8.17 (*)
|   |   |-- arboard v3.7.0
|   |   |   |-- image v0.25.10
|   |   |   |   |-- bytemuck v1.25.2 (*)
|   |   |   |   |-- byteorder-lite v0.1.0
|   |   |   |   |-- moxcms v0.8.2
|   |   |   |   |   |-- num-traits v0.2.19
|   |   |   |   |   |   [build-dependencies]
|   |   |   |   |   |   `-- autocfg v1.5.2
|   |   |   |   |   `-- pxfm v0.2.2
|   |   |   |   |-- num-traits v0.2.19 (*)
|   |   |   |   `-- png v0.18.1
|   |   |   |       |-- bitflags v2.13.2
|   |   |   |       |-- crc32fast v1.5.6 (*)
|   |   |   |       |-- fdeflate v0.3.7
|   |   |   |       |   `-- simd-adler32 v0.3.10
|   |   |   |       |-- flate2 v1.1.11
|   |   |   |       |   |-- crc32fast v1.5.6 (*)
|   |   |   |       |   |-- miniz_oxide v0.9.1
|   |   |   |       |   |   |-- adler2 v2.0.1
|   |   |   |       |   |   `-- simd-adler32 v0.3.10
|   |   |   |       |   `-- zlib-rs v0.6.10
|   |   |   |       `-- miniz_oxide v0.8.9
|   |   |   |           |-- adler2 v2.0.1
|   |   |   |           `-- simd-adler32 v0.3.10
|   |   |   |-- log v0.4.35
|   |   |   |-- parking_lot v0.12.5 (*)
|   |   |   |-- percent-encoding v2.3.2
|   |   |   `-- x11rb v0.13.2
|   |   |       |-- as-raw-xcb-connection v1.0.1
|   |   |       |-- gethostname v1.1.0
|   |   |       |   `-- rustix v1.1.6
|   |   |       |       |-- bitflags v2.13.2
|   |   |       |       `-- linux-raw-sys v0.12.1
|   |   |       |-- libc v0.2.192
|   |   |       |-- libloading v0.8.9
|   |   |       |   `-- cfg-if v1.0.5
|   |   |       |-- once_cell v1.21.4
|   |   |       |-- rustix v1.1.6 (*)
|   |   |       `-- x11rb-protocol v0.13.2
|   |   |-- bytemuck v1.25.2 (*)
|   |   |-- egui v0.31.1 (*)
|   |   |-- log v0.4.35
|   |   |-- profiling v1.0.18
|   |   |-- raw-window-handle v0.6.2
|   |   |-- smithay-clipboard v0.7.3
|   |   |   |-- libc v0.2.192
|   |   |   |-- smithay-client-toolkit v0.20.0
|   |   |   |   |-- bitflags v2.13.2
|   |   |   |   |-- calloop v0.14.5
|   |   |   |   |   |-- bitflags v2.13.2
|   |   |   |   |   |-- polling v3.12.0
|   |   |   |   |   |   |-- cfg-if v1.0.5
|   |   |   |   |   |   `-- rustix v1.1.6 (*)
|   |   |   |   |   |-- rustix v1.1.6 (*)
|   |   |   |   |   `-- tracing v0.1.45
|   |   |   |   |       |-- log v0.4.35
|   |   |   |   |       |-- pin-project-lite v0.2.19
|   |   |   |   |       |-- tracing-attributes v0.1.32 (proc-macro)
|   |   |   |   |       |   |-- proc-macro2 v1.0.107 (*)
|   |   |   |   |       |   |-- quote v1.0.47 (*)
|   |   |   |   |       |   `-- syn v3.0.10 (*)
|   |   |   |   |       `-- tracing-core v0.1.37
|   |   |   |   |-- calloop-wayland-source v0.4.2
|   |   |   |   |   |-- calloop v0.14.5 (*)
|   |   |   |   |   |-- rustix v1.1.6 (*)
|   |   |   |   |   |-- wayland-backend v0.3.17
|   |   |   |   |   |   |-- downcast-rs v1.2.1
|   |   |   |   |   |   |-- rustix v1.1.6 (*)
|   |   |   |   |   |   |-- scoped-tls v1.0.1
|   |   |   |   |   |   |-- smallvec v1.16.7
|   |   |   |   |   |   `-- wayland-sys v0.31.11
|   |   |   |   |   |       |-- dlib v0.5.3
|   |   |   |   |   |       |   `-- libloading v0.8.9 (*)
|   |   |   |   |   |       |-- log v0.4.35
|   |   |   |   |   |       `-- once_cell v1.21.4
|   |   |   |   |   |       [build-dependencies]
|   |   |   |   |   |       `-- pkg-config v0.3.34
|   |   |   |   |   |   [build-dependencies]
|   |   |   |   |   |   `-- cc v1.15.0
|   |   |   |   |   |       |-- find-msvc-tools v0.1.18
|   |   |   |   |   |       |-- jobserver v0.1.36
|   |   |   |   |   |       |   `-- getrandom v0.4.4
|   |   |   |   |   |       |       `-- cfg-if v1.0.5
|   |   |   |   |   |       `-- shlex v2.0.1
|   |   |   |   |   `-- wayland-client v0.31.15
|   |   |   |   |       |-- bitflags v2.13.2
|   |   |   |   |       |-- rustix v1.1.6 (*)
|   |   |   |   |       |-- wayland-backend v0.3.17 (*)
|   |   |   |   |       `-- wayland-scanner v0.31.11 (proc-macro)
|   |   |   |   |           |-- proc-macro2 v1.0.107 (*)
|   |   |   |   |           |-- quick-xml v0.41.0
|   |   |   |   |           |   `-- memchr v2.8.4
|   |   |   |   |           `-- quote v1.0.47 (*)
|   |   |   |   |-- cursor-icon v1.2.0
|   |   |   |   |-- libc v0.2.192
|   |   |   |   |-- log v0.4.35
|   |   |   |   |-- memmap2 v0.9.12
|   |   |   |   |   `-- libc v0.2.192
|   |   |   |   |-- rustix v1.1.6 (*)
|   |   |   |   |-- thiserror v2.0.21
|   |   |   |   |   `-- thiserror-impl v2.0.21 (proc-macro)
|   |   |   |   |       |-- proc-macro2 v1.0.107 (*)
|   |   |   |   |       |-- quote v1.0.47 (*)
|   |   |   |   |       `-- syn v3.0.10 (*)
|   |   |   |   |-- wayland-backend v0.3.17 (*)
|   |   |   |   |-- wayland-client v0.31.15 (*)
|   |   |   |   |-- wayland-csd-frame v0.3.0
|   |   |   |   |   |-- bitflags v2.13.2
|   |   |   |   |   |-- cursor-icon v1.2.0
|   |   |   |   |   `-- wayland-backend v0.3.17 (*)
|   |   |   |   |-- wayland-cursor v0.31.14
|   |   |   |   |   |-- rustix v1.1.6 (*)
|   |   |   |   |   |-- wayland-client v0.31.15 (*)
|   |   |   |   |   `-- xcursor v0.3.12
|   |   |   |   |-- wayland-protocols v0.32.13
|   |   |   |   |   |-- bitflags v2.13.2
|   |   |   |   |   |-- wayland-backend v0.3.17 (*)
|   |   |   |   |   |-- wayland-client v0.31.15 (*)
|   |   |   |   |   `-- wayland-scanner v0.31.11 (proc-macro) (*)
|   |   |   |   |-- wayland-protocols-experimental v20250721.0.1
|   |   |   |   |   |-- bitflags v2.13.2
|   |   |   |   |   |-- wayland-backend v0.3.17 (*)
|   |   |   |   |   |-- wayland-client v0.31.15 (*)
|   |   |   |   |   |-- wayland-protocols v0.32.13 (*)
|   |   |   |   |   `-- wayland-scanner v0.31.11 (proc-macro) (*)
|   |   |   |   |-- wayland-protocols-misc v0.3.12
|   |   |   |   |   |-- bitflags v2.13.2
|   |   |   |   |   |-- wayland-backend v0.3.17 (*)
|   |   |   |   |   |-- wayland-client v0.31.15 (*)
|   |   |   |   |   |-- wayland-protocols v0.32.13 (*)
|   |   |   |   |   `-- wayland-scanner v0.31.11 (proc-macro) (*)
|   |   |   |   |-- wayland-protocols-wlr v0.3.12
|   |   |   |   |   |-- bitflags v2.13.2
|   |   |   |   |   |-- wayland-backend v0.3.17 (*)
|   |   |   |   |   |-- wayland-client v0.31.15 (*)
|   |   |   |   |   |-- wayland-protocols v0.32.13 (*)
|   |   |   |   |   `-- wayland-scanner v0.31.11 (proc-macro) (*)
|   |   |   |   |-- wayland-scanner v0.31.11 (proc-macro) (*)
|   |   |   |   `-- xkeysym v0.2.1
|   |   |   `-- wayland-backend v0.3.17 (*)
|   |   |-- web-time v1.1.0
|   |   |-- webbrowser v1.2.8
|   |   |   |-- log v0.4.35
|   |   |   `-- url v2.5.9
|   |   |       |-- form_urlencoded v1.2.3
|   |   |       |   `-- percent-encoding v2.3.2
|   |   |       |-- idna v1.1.0
|   |   |       |   |-- idna_adapter v1.2.2
|   |   |       |   |   |-- icu_normalizer v2.4.0
|   |   |       |   |   |   |-- icu_collections v2.4.0
|   |   |       |   |   |   |   |-- displaydoc v0.2.7 (proc-macro)
|   |   |       |   |   |   |   |   |-- proc-macro2 v1.0.107 (*)
|   |   |       |   |   |   |   |   |-- quote v1.0.47 (*)
|   |   |       |   |   |   |   |   `-- syn v3.0.10 (*)
|   |   |       |   |   |   |   |-- potential_utf v0.1.6
|   |   |       |   |   |   |   |   `-- zerovec v0.11.9
|   |   |       |   |   |   |   |       |-- yoke v0.8.4
|   |   |       |   |   |   |   |       |   |-- stable_deref_trait v1.2.1
|   |   |       |   |   |   |   |       |   |-- yoke-derive v0.8.4 (proc-macro)
|   |   |       |   |   |   |   |       |   |   |-- proc-macro2 v1.0.107 (*)
|   |   |       |   |   |   |   |       |   |   |-- quote v1.0.47 (*)
|   |   |       |   |   |   |   |       |   |   |-- syn v3.0.10 (*)
|   |   |       |   |   |   |   |       |   |   `-- synstructure v0.14.0
|   |   |       |   |   |   |   |       |   |       |-- proc-macro2 v1.0.107 (*)
|   |   |       |   |   |   |   |       |   |       |-- quote v1.0.47 (*)
|   |   |       |   |   |   |   |       |   |       `-- syn v3.0.10 (*)
|   |   |       |   |   |   |   |       |   `-- zerofrom v0.1.8
|   |   |       |   |   |   |   |       |       `-- zerofrom-derive v0.1.8 (proc-macro)
|   |   |       |   |   |   |   |       |           |-- proc-macro2 v1.0.107 (*)
|   |   |       |   |   |   |   |       |           |-- quote v1.0.47 (*)
|   |   |       |   |   |   |   |       |           |-- syn v3.0.10 (*)
|   |   |       |   |   |   |   |       |           `-- synstructure v0.14.0 (*)
|   |   |       |   |   |   |   |       |-- zerofrom v0.1.8 (*)
|   |   |       |   |   |   |   |       `-- zerovec-derive v0.11.7 (proc-macro)
|   |   |       |   |   |   |   |           |-- proc-macro2 v1.0.107 (*)
|   |   |       |   |   |   |   |           |-- quote v1.0.47 (*)
|   |   |       |   |   |   |   |           `-- syn v3.0.10 (*)
|   |   |       |   |   |   |   |-- utf8_iter v1.1.0
|   |   |       |   |   |   |   |   `-- utf_types v1.0.0
|   |   |       |   |   |   |   |-- yoke v0.8.4 (*)
|   |   |       |   |   |   |   |-- zerofrom v0.1.8 (*)
|   |   |       |   |   |   |   `-- zerovec v0.11.9 (*)
|   |   |       |   |   |   |-- icu_normalizer_data v2.4.0
|   |   |       |   |   |   |-- icu_provider v2.4.0
|   |   |       |   |   |   |   |-- displaydoc v0.2.7 (proc-macro) (*)
|   |   |       |   |   |   |   |-- icu_locale_core v2.4.0
|   |   |       |   |   |   |   |   |-- displaydoc v0.2.7 (proc-macro) (*)
|   |   |       |   |   |   |   |   |-- litemap v0.8.3
|   |   |       |   |   |   |   |   |-- tinystr v0.8.5
|   |   |       |   |   |   |   |   |   |-- displaydoc v0.2.7 (proc-macro) (*)
|   |   |       |   |   |   |   |   |   `-- zerovec v0.11.9 (*)
|   |   |       |   |   |   |   |   |-- writeable v0.6.4
|   |   |       |   |   |   |   |   `-- zerovec v0.11.9 (*)
|   |   |       |   |   |   |   |-- writeable v0.6.4
|   |   |       |   |   |   |   |-- yoke v0.8.4 (*)
|   |   |       |   |   |   |   |-- zerofrom v0.1.8 (*)
|   |   |       |   |   |   |   |-- zerotrie v0.2.5
|   |   |       |   |   |   |   |   |-- displaydoc v0.2.7 (proc-macro) (*)
|   |   |       |   |   |   |   |   |-- yoke v0.8.4 (*)
|   |   |       |   |   |   |   |   `-- zerofrom v0.1.8 (*)
|   |   |       |   |   |   |   `-- zerovec v0.11.9 (*)
|   |   |       |   |   |   |-- smallvec v1.16.7
|   |   |       |   |   |   `-- zerovec v0.11.9 (*)
|   |   |       |   |   `-- icu_properties v2.4.0
|   |   |       |   |       |-- displaydoc v0.2.7 (proc-macro) (*)
|   |   |       |   |       |-- icu_collections v2.4.0 (*)
|   |   |       |   |       |-- icu_locale_core v2.4.0 (*)
|   |   |       |   |       |-- icu_properties_data v2.4.0
|   |   |       |   |       |-- icu_provider v2.4.0 (*)
|   |   |       |   |       |-- zerotrie v0.2.5 (*)
|   |   |       |   |       `-- zerovec v0.11.9 (*)
|   |   |       |   |-- smallvec v1.16.7
|   |   |       |   `-- utf8_iter v1.1.0 (*)
|   |   |       |-- percent-encoding v2.3.2
|   |   |       |-- serde v1.0.230
|   |   |       |   |-- serde_core v1.0.230
|   |   |       |   `-- serde_derive v1.0.230 (proc-macro)
|   |   |       |       |-- proc-macro2 v1.0.107 (*)
|   |   |       |       |-- quote v1.0.47 (*)
|   |   |       |       `-- syn v3.0.10 (*)
|   |   |       `-- serde_derive v1.0.230 (proc-macro) (*)
|   |   `-- winit v0.30.13
|   |       |-- ahash v0.8.17 (*)
|   |       |-- bitflags v2.13.2
|   |       |-- bytemuck v1.25.2 (*)
|   |       |-- calloop v0.13.0
|   |       |   |-- bitflags v2.13.2
|   |       |   |-- log v0.4.35
|   |       |   |-- polling v3.12.0 (*)
|   |       |   |-- rustix v0.38.44
|   |       |   |   |-- bitflags v2.13.2
|   |       |   |   `-- linux-raw-sys v0.4.15
|   |       |   |-- slab v0.4.12
|   |       |   `-- thiserror v1.0.69
|   |       |       `-- thiserror-impl v1.0.69 (proc-macro)
|   |       |           |-- proc-macro2 v1.0.107 (*)
|   |       |           |-- quote v1.0.47 (*)
|   |       |           `-- syn v2.0.119
|   |       |               |-- proc-macro2 v1.0.107 (*)
|   |       |               |-- quote v1.0.47 (*)
|   |       |               `-- unicode-ident v1.0.27
|   |       |-- cursor-icon v1.2.0
|   |       |-- dpi v0.1.2
|   |       |-- libc v0.2.192
|   |       |-- memmap2 v0.9.12 (*)
|   |       |-- percent-encoding v2.3.2
|   |       |-- raw-window-handle v0.6.2
|   |       |-- rustix v0.38.44 (*)
|   |       |-- smithay-client-toolkit v0.19.2
|   |       |   |-- bitflags v2.13.2
|   |       |   |-- calloop v0.13.0 (*)
|   |       |   |-- calloop-wayland-source v0.3.0
|   |       |   |   |-- calloop v0.13.0 (*)
|   |       |   |   |-- rustix v0.38.44 (*)
|   |       |   |   |-- wayland-backend v0.3.17 (*)
|   |       |   |   `-- wayland-client v0.31.15 (*)
|   |       |   |-- cursor-icon v1.2.0
|   |       |   |-- libc v0.2.192
|   |       |   |-- log v0.4.35
|   |       |   |-- memmap2 v0.9.12 (*)
|   |       |   |-- rustix v0.38.44 (*)
|   |       |   |-- thiserror v1.0.69 (*)
|   |       |   |-- wayland-backend v0.3.17 (*)
|   |       |   |-- wayland-client v0.31.15 (*)
|   |       |   |-- wayland-csd-frame v0.3.0 (*)
|   |       |   |-- wayland-cursor v0.31.14 (*)
|   |       |   |-- wayland-protocols v0.32.13 (*)
|   |       |   |-- wayland-protocols-wlr v0.3.12 (*)
|   |       |   |-- wayland-scanner v0.31.11 (proc-macro) (*)
|   |       |   `-- xkeysym v0.2.1
|   |       |-- smol_str v0.2.2
|   |       |-- tracing v0.1.45 (*)
|   |       |-- wayland-backend v0.3.17 (*)
|   |       |-- wayland-client v0.31.15 (*)
|   |       |-- wayland-protocols v0.32.13 (*)
|   |       |-- wayland-protocols-plasma v0.3.12
|   |       |   |-- bitflags v2.13.2
|   |       |   |-- wayland-backend v0.3.17 (*)
|   |       |   |-- wayland-client v0.31.15 (*)
|   |       |   |-- wayland-protocols v0.32.13 (*)
|   |       |   `-- wayland-scanner v0.31.11 (proc-macro) (*)
|   |       |-- x11-dl v2.21.0
|   |       |   |-- libc v0.2.192
|   |       |   `-- once_cell v1.21.4
|   |       |   [build-dependencies]
|   |       |   `-- pkg-config v0.3.34
|   |       |-- x11rb v0.13.2 (*)
|   |       `-- xkbcommon-dl v0.4.2
|   |           |-- bitflags v2.13.2
|   |           |-- dlib v0.5.3 (*)
|   |           |-- log v0.4.35
|   |           |-- once_cell v1.21.4
|   |           `-- xkeysym v0.2.1
|   |       [build-dependencies]
|   |       `-- cfg_aliases v0.2.2
|   |-- egui_glow v0.31.1
|   |   |-- ahash v0.8.17 (*)
|   |   |-- bytemuck v1.25.2 (*)
|   |   |-- egui v0.31.1 (*)
|   |   |-- glow v0.16.0
|   |   |-- log v0.4.35
|   |   |-- memoffset v0.9.1
|   |   |   [build-dependencies]
|   |   |   `-- autocfg v1.5.2
|   |   `-- profiling v1.0.18
|   |-- glow v0.16.0
|   |-- glutin v0.32.3
|   |   |-- bitflags v2.13.2
|   |   |-- glutin_egl_sys v0.7.1
|   |   |   [build-dependencies]
|   |   |   `-- gl_generator v0.14.0
|   |   |       |-- khronos_api v3.1.0
|   |   |       |-- log v0.4.35
|   |   |       `-- xml-rs v0.8.29
|   |   |-- glutin_glx_sys v0.6.1
|   |   |   `-- x11-dl v2.21.0 (*)
|   |   |   [build-dependencies]
|   |   |   `-- gl_generator v0.14.0 (*)
|   |   |-- libloading v0.8.9 (*)
|   |   |-- once_cell v1.21.4
|   |   |-- raw-window-handle v0.6.2
|   |   |-- wayland-sys v0.31.11 (*)
|   |   `-- x11-dl v2.21.0 (*)
|   |   [build-dependencies]
|   |   `-- cfg_aliases v0.2.2
|   |-- glutin-winit v0.5.0
|   |   |-- glutin v0.32.3 (*)
|   |   |-- raw-window-handle v0.6.2
|   |   `-- winit v0.30.13 (*)
|   |   [build-dependencies]
|   |   `-- cfg_aliases v0.2.2
|   |-- image v0.25.10 (*)
|   |-- log v0.4.35
|   |-- parking_lot v0.12.5 (*)
|   |-- profiling v1.0.18
|   |-- raw-window-handle v0.6.2
|   |-- static_assertions v1.1.0
|   |-- web-time v1.1.0
|   `-- winit v0.30.13 (*)
|-- getrandom v0.3.4
|   |-- cfg-if v1.0.5
|   `-- libc v0.2.192
|-- iana-time-zone v0.1.65
|-- libc v0.2.192
|-- minisign-verify v0.2.5
|-- rfd v0.15.4
|   |-- ashpd v0.11.1
|   |   |-- async-fs v2.3.0
|   |   |   |-- async-lock v3.5.0
|   |   |   |   |-- event-listener v5.4.2
|   |   |   |   |   |-- parking v2.2.1
|   |   |   |   |   `-- pin-project-lite v0.2.19
|   |   |   |   |-- event-listener-strategy v0.5.4
|   |   |   |   |   |-- event-listener v5.4.2 (*)
|   |   |   |   |   `-- pin-project-lite v0.2.19
|   |   |   |   `-- pin-project-lite v0.2.19
|   |   |   |-- blocking v1.7.0
|   |   |   |   |-- async-channel v2.5.0
|   |   |   |   |   |-- concurrent-queue v2.5.0
|   |   |   |   |   |   `-- crossbeam-utils v0.8.23
|   |   |   |   |   |-- event-listener-strategy v0.5.4 (*)
|   |   |   |   |   |-- futures-core v0.3.34
|   |   |   |   |   `-- pin-project-lite v0.2.19
|   |   |   |   |-- async-task v4.8.0
|   |   |   |   |-- futures-io v0.3.34
|   |   |   |   |-- futures-lite v2.7.0
|   |   |   |   |   |-- fastrand v2.5.0
|   |   |   |   |   |-- futures-core v0.3.34
|   |   |   |   |   |-- futures-io v0.3.34
|   |   |   |   |   |-- parking v2.2.1
|   |   |   |   |   `-- pin-project-lite v0.2.19
|   |   |   |   `-- piper v0.2.5
|   |   |   |       |-- atomic-waker v1.1.2
|   |   |   |       |-- fastrand v2.5.0
|   |   |   |       `-- futures-io v0.3.34
|   |   |   `-- futures-lite v2.7.0 (*)
|   |   |-- async-net v2.0.0
|   |   |   |-- async-io v2.7.0
|   |   |   |   |-- cfg-if v1.0.5
|   |   |   |   |-- concurrent-queue v2.5.0 (*)
|   |   |   |   |-- futures-io v0.3.34
|   |   |   |   |-- futures-lite v2.7.0 (*)
|   |   |   |   |-- parking v2.2.1
|   |   |   |   |-- polling v3.12.0 (*)
|   |   |   |   |-- rustix v1.1.6 (*)
|   |   |   |   `-- slab v0.4.12
|   |   |   |   [build-dependencies]
|   |   |   |   `-- autocfg v1.5.2
|   |   |   |-- blocking v1.7.0 (*)
|   |   |   `-- futures-lite v2.7.0 (*)
|   |   |-- enumflags2 v0.7.12
|   |   |   |-- enumflags2_derive v0.7.12 (proc-macro)
|   |   |   |   |-- proc-macro2 v1.0.107 (*)
|   |   |   |   |-- quote v1.0.47 (*)
|   |   |   |   `-- syn v2.0.119 (*)
|   |   |   `-- serde v1.0.230 (*)
|   |   |-- futures-channel v0.3.34
|   |   |   `-- futures-core v0.3.34
|   |   |-- futures-util v0.3.34
|   |   |   |-- futures-core v0.3.34
|   |   |   |-- futures-io v0.3.34
|   |   |   |-- futures-macro v0.3.34 (proc-macro)
|   |   |   |   |-- proc-macro2 v1.0.107 (*)
|   |   |   |   |-- quote v1.0.47 (*)
|   |   |   |   `-- syn v3.0.10 (*)
|   |   |   |-- futures-task v0.3.34
|   |   |   |-- memchr v2.8.4
|   |   |   |-- pin-project-lite v0.2.19
|   |   |   `-- slab v0.4.12
|   |   |-- rand v0.9.5
|   |   |   |-- rand_chacha v0.9.0
|   |   |   |   |-- ppv-lite86 v0.2.21
|   |   |   |   |   `-- zerocopy v0.8.66
|   |   |   |   `-- rand_core v0.9.5
|   |   |   |       `-- getrandom v0.3.4 (*)
|   |   |   `-- rand_core v0.9.5 (*)
|   |   |-- raw-window-handle v0.6.2
|   |   |-- serde v1.0.230 (*)
|   |   |-- serde_repr v0.1.21 (proc-macro)
|   |   |   |-- proc-macro2 v1.0.107 (*)
|   |   |   |-- quote v1.0.47 (*)
|   |   |   `-- syn v3.0.10 (*)
|   |   |-- url v2.5.9 (*)
|   |   |-- wayland-backend v0.3.17 (*)
|   |   |-- wayland-client v0.31.15 (*)
|   |   |-- wayland-protocols v0.32.13 (*)
|   |   `-- zbus v5.19.1
|   |       |-- async-broadcast v0.7.2
|   |       |   |-- event-listener v5.4.2 (*)
|   |       |   |-- event-listener-strategy v0.5.4 (*)
|   |       |   |-- futures-core v0.3.34
|   |       |   `-- pin-project-lite v0.2.19
|   |       |-- async-executor v1.14.1
|   |       |   |-- async-task v4.8.0
|   |       |   |-- concurrent-queue v2.5.0 (*)
|   |       |   |-- fastrand v2.5.0
|   |       |   |-- futures-lite v2.7.0 (*)
|   |       |   |-- pin-project-lite v0.2.19
|   |       |   `-- slab v0.4.12
|   |       |-- async-io v2.7.0 (*)
|   |       |-- async-lock v3.5.0 (*)
|   |       |-- async-process v2.6.0
|   |       |   |-- async-channel v2.5.0 (*)
|   |       |   |-- async-io v2.7.0 (*)
|   |       |   |-- async-lock v3.5.0 (*)
|   |       |   |-- async-signal v0.2.15
|   |       |   |   |-- async-io v2.7.0 (*)
|   |       |   |   |-- cfg-if v1.0.5
|   |       |   |   |-- futures-core v0.3.34
|   |       |   |   |-- futures-io v0.3.34
|   |       |   |   |-- rustix v1.1.6 (*)
|   |       |   |   `-- signal-hook-registry v1.4.9
|   |       |   |       |-- errno v0.3.15
|   |       |   |       |   `-- libc v0.2.192
|   |       |   |       `-- libc v0.2.192
|   |       |   |-- async-task v4.8.0
|   |       |   |-- cfg-if v1.0.5
|   |       |   |-- event-listener v5.4.2 (*)
|   |       |   |-- futures-lite v2.7.0 (*)
|   |       |   `-- rustix v1.1.6 (*)
|   |       |-- async-recursion v1.2.0 (proc-macro)
|   |       |   |-- proc-macro2 v1.0.107 (*)
|   |       |   |-- quote v1.0.47 (*)
|   |       |   `-- syn v3.0.10 (*)
|   |       |-- async-task v4.8.0
|   |       |-- async-trait v0.1.92 (proc-macro)
|   |       |   |-- proc-macro2 v1.0.107 (*)
|   |       |   |-- quote v1.0.47 (*)
|   |       |   `-- syn v3.0.10 (*)
|   |       |-- blocking v1.7.0 (*)
|   |       |-- enumflags2 v0.7.12 (*)
|   |       |-- event-listener v5.4.2 (*)
|   |       |-- futures-core v0.3.34
|   |       |-- futures-lite v2.7.0 (*)
|   |       |-- hex v0.4.3
|   |       |-- libc v0.2.192
|   |       |-- ordered-stream v0.2.1
|   |       |   |-- futures-core v0.3.34
|   |       |   `-- pin-project-lite v0.2.19
|   |       |-- rustix v1.1.6 (*)
|   |       |-- serde v1.0.230 (*)
|   |       |-- serde_repr v0.1.21 (proc-macro) (*)
|   |       |-- tracing v0.1.45 (*)
|   |       |-- uuid v1.29.3
|   |       |   `-- serde_core v1.0.230
|   |       |-- winnow v1.0.5
|   |       |-- zbus_macros v5.19.1 (proc-macro)
|   |       |   |-- proc-macro-crate v3.5.0
|   |       |   |   `-- toml_edit v0.25.22+spec-1.1.0
|   |       |   |       |-- indexmap v2.15.0
|   |       |   |       |   |-- equivalent v1.0.3
|   |       |   |       |   `-- hashbrown v0.17.2
|   |       |   |       |-- toml_datetime v1.1.3+spec-1.1.0
|   |       |   |       |   `-- serde_core v1.0.230
|   |       |   |       |-- toml_parser v1.1.7+spec-1.1.0
|   |       |   |       |   `-- winnow v1.0.5
|   |       |   |       `-- winnow v1.0.5
|   |       |   |-- proc-macro2 v1.0.107 (*)
|   |       |   |-- quote v1.0.47 (*)
|   |       |   |-- syn v3.0.10 (*)
|   |       |   |-- zbus_names v4.3.5
|   |       |   |   |-- serde v1.0.230
|   |       |   |   |   |-- serde_core v1.0.230
|   |       |   |   |   `-- serde_derive v1.0.230 (proc-macro) (*)
|   |       |   |   |-- winnow v1.0.5
|   |       |   |   `-- zvariant v5.15.1
|   |       |   |       |-- endi v1.1.1
|   |       |   |       |-- enumflags2 v0.7.12
|   |       |   |       |   |-- enumflags2_derive v0.7.12 (proc-macro) (*)
|   |       |   |       |   `-- serde v1.0.230 (*)
|   |       |   |       |-- serde v1.0.230 (*)
|   |       |   |       |-- winnow v1.0.5
|   |       |   |       |-- zcheapstr v1.4.0
|   |       |   |       |   `-- serde v1.0.230 (*)
|   |       |   |       |-- zvariant_derive v5.15.1 (proc-macro)
|   |       |   |       |   |-- proc-macro-crate v3.5.0 (*)
|   |       |   |       |   |-- proc-macro2 v1.0.107 (*)
|   |       |   |       |   |-- quote v1.0.47 (*)
|   |       |   |       |   |-- syn v3.0.10 (*)
|   |       |   |       |   `-- zvariant_utils v4.2.0
|   |       |   |       |       |-- proc-macro2 v1.0.107 (*)
|   |       |   |       |       |-- quote v1.0.47 (*)
|   |       |   |       |       |-- serde v1.0.230 (*)
|   |       |   |       |       |-- syn v3.0.10 (*)
|   |       |   |       |       `-- winnow v1.0.5
|   |       |   |       `-- zvariant_utils v4.2.0 (*)
|   |       |   |-- zvariant v5.15.1 (*)
|   |       |   `-- zvariant_utils v4.2.0 (*)
|   |       |-- zbus_names v4.3.5
|   |       |   |-- serde v1.0.230 (*)
|   |       |   |-- winnow v1.0.5
|   |       |   `-- zvariant v5.15.1
|   |       |       |-- endi v1.1.1
|   |       |       |-- enumflags2 v0.7.12 (*)
|   |       |       |-- serde v1.0.230 (*)
|   |       |       |-- url v2.5.9 (*)
|   |       |       |-- winnow v1.0.5
|   |       |       |-- zcheapstr v1.4.0
|   |       |       |   `-- serde v1.0.230 (*)
|   |       |       |-- zvariant_derive v5.15.1 (proc-macro) (*)
|   |       |       `-- zvariant_utils v4.2.0
|   |       |           |-- proc-macro2 v1.0.107
|   |       |           |   `-- unicode-ident v1.0.27
|   |       |           |-- quote v1.0.47
|   |       |           |   `-- proc-macro2 v1.0.107 (*)
|   |       |           |-- serde v1.0.230 (*)
|   |       |           |-- syn v3.0.10
|   |       |           |   |-- proc-macro2 v1.0.107 (*)
|   |       |           |   |-- quote v1.0.47 (*)
|   |       |           |   `-- unicode-ident v1.0.27
|   |       |           `-- winnow v1.0.5
|   |       `-- zvariant v5.15.1 (*)
|   |-- log v0.4.35
|   |-- pollster v0.4.0
|   |-- raw-window-handle v0.6.2
|   `-- urlencoding v2.1.3
|-- serde v1.0.230 (*)
|-- serde_json v1.0.157
|   |-- itoa v1.0.19
|   |-- memchr v2.8.4
|   |-- serde_core v1.0.230
|   `-- zmij v1.0.23
|-- sha-crypt v0.5.0
|   |-- base64ct v1.8.3
|   |-- rand v0.8.8
|   |   |-- libc v0.2.192
|   |   |-- rand_chacha v0.3.1
|   |   |   |-- ppv-lite86 v0.2.21 (*)
|   |   |   `-- rand_core v0.6.4 (*)
|   |   `-- rand_core v0.6.4 (*)
|   |-- sha2 v0.10.9
|   |   |-- cfg-if v1.0.5
|   |   |-- cpufeatures v0.2.17
|   |   `-- digest v0.10.7 (*)
|   `-- subtle v2.6.1
|-- sha2 v0.10.9 (*)
|-- tar v0.4.47
|   |-- filetime v0.2.30
|   |   |-- cfg-if v1.0.5
|   |   `-- libc v0.2.192
|   `-- libc v0.2.192
|-- ureq v3.6.0
|   |-- base64 v0.23.1
|   |-- log v0.4.35
|   |-- percent-encoding v2.3.2
|   |-- rustls v0.23.49
|   |   |-- aws-lc-rs v1.20.0
|   |   |   |-- aws-lc-sys v0.48.0
|   |   |   |   [build-dependencies]
|   |   |   |   |-- cc v1.15.0 (*)
|   |   |   |   |-- cmake v0.1.58
|   |   |   |   |   `-- cc v1.15.0 (*)
|   |   |   |   `-- dunce v1.0.5
|   |   |   `-- zeroize v1.9.2
|   |   |       `-- zeroize_derive v1.5.0 (proc-macro)
|   |   |           |-- proc-macro2 v1.0.107 (*)
|   |   |           |-- quote v1.0.47 (*)
|   |   |           `-- syn v2.0.119 (*)
|   |   |-- log v0.4.35
|   |   |-- once_cell v1.21.4
|   |   |-- rustls-pki-types v1.16.0
|   |   |   `-- zeroize v1.9.2 (*)
|   |   |-- rustls-webpki v0.103.17
|   |   |   |-- aws-lc-rs v1.20.0 (*)
|   |   |   |-- rustls-pki-types v1.16.0 (*)
|   |   |   `-- untrusted v0.9.0
|   |   |-- subtle v2.6.1
|   |   `-- zeroize v1.9.2 (*)
|   |-- rustls-pki-types v1.16.0 (*)
|   |-- ureq-proto v0.7.2
|   |   |-- base64 v0.23.1
|   |   |-- http v1.6.0
|   |   |   |-- bytes v1.12.2
|   |   |   `-- itoa v1.0.19
|   |   |-- httparse v1.10.1
|   |   `-- log v0.4.35
|   |-- utf8-zero v0.8.1
|   `-- webpki-roots v1.0.12
|       `-- rustls-pki-types v1.16.0 (*)
`-- zip v9.10.1
    |-- constant_time_eq v0.6.2
    |   [build-dependencies]
    |   `-- rustversion v1.0.23 (proc-macro)
    |-- crc32fast v1.5.6 (*)
    |-- flate2 v1.1.11 (*)
    |-- getrandom v0.4.4 (*)
    |-- indexmap v2.15.0
    |   |-- equivalent v1.0.3
    |   `-- hashbrown v0.17.2
    |-- libc v0.2.192
    |-- memchr v2.8.4
    |-- typed-path v0.13.0
    |-- zeroize v1.9.2 (*)
    `-- zopfli v0.8.4
        |-- bumpalo v3.20.4
        |-- crc32fast v1.5.6 (*)
        |-- log v0.4.35
        `-- simd-adler32 v0.3.10
[build-dependencies]
`-- winresource v0.1.34
    |-- toml v1.2.3+spec-1.1.0
    |   |-- serde_core v1.0.230
    |   |-- serde_spanned v1.1.3
    |   |   `-- serde_core v1.0.230
    |   |-- toml_datetime v1.1.3+spec-1.1.0 (*)
    |   |-- toml_parser v1.1.7+spec-1.1.0 (*)
    |   `-- winnow v1.0.5
    `-- version_check v0.9.5
```
