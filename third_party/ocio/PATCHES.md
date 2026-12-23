# OpenColorIO and its dependencies, vendored

The upstream release tarballs, byte for byte as published, built static by
`build_ocio.rs` (included by the crate's `build.rs` with the `ocio`
feature; needs CMake). Licences: `licenses/` (each upstream LICENSE /
COPYING, unchanged). All are permissive (BSD-3-Clause, MIT, zlib).

| Tarball | Upstream | sha256 | Checked against |
|---|---|---|---|
| `OpenColorIO-2.6.0.tar.gz` | github.com/AcademySoftwareFoundation/OpenColorIO, release v2.6.0 | `9271f4cb7751b465daf0e178323aef3f3fdf7595908ee4bb6442cceb73a24296` | the release asset's published digest |
| `expat-2.8.4.tar.xz` | github.com/libexpat/libexpat, release R_2_8_4 | `656ae1cc8da3b4ea513bb4e254f33e6243938084c0ec6239da873376b09985a7` | the release asset's published digest |
| `yaml-cpp-yaml-cpp-0.9.0.tar.gz` | github.com/jbeder/yaml-cpp, release yaml-cpp-0.9.0 | `298593d9c440fd9034b8b193d96318b76d49bc97c6ceadb7b0836edf0b6d7539` | the release asset's published digest |
| `Imath-3.2.3.tar.gz` | github.com/AcademySoftwareFoundation/Imath, release v3.2.3 | `72f498e7073890a2a1b870e453908a07c9725f9d1384527043a38578bfb4ef31` | the release asset's published digest |
| `zlib-1.3.2.tar.xz` | github.com/madler/zlib, release v1.3.2 | `d7a0654783a4da529d1bb793b7ad9c3318020af77667bcae35f95d0e42a792f3` | the release asset's published digest |
| `pystring-1.1.4.tar.gz` | github.com/imageworks/pystring, tag v1.1.4 (commit `7d16bc814ccb4cad03c300dcb77440034caa84f7`) | `49da0fe2a049340d3c45cce530df63a2278af936003642330287b68cefd788fb` | no published tarball: GitHub's tag archive, its files identical to the tag's git tree |
| `minizip-ng-4.2.2.tar.gz` | github.com/zlib-ng/minizip-ng, tag 4.2.2 (commit `7b2387161c542fa9f427352dcdef76097d0d692b`) | `71af7b9799856d8b03619df3949e9c1be9703f8de0795af71399ba283cb27aac` | no published source tarball: GitHub's tag archive, its files identical to the tag's git tree |

Digests were read from GitHub's release API (`gh api
repos/<repo>/releases/tags/<tag>`, each asset's `digest`) on 2026-12-23. The
versions are the ones OCIO 2.6.0 recommends (`share/cmake/modules/FindExtPackages.cmake`).
To check: `sha256sum third_party/ocio/*.tar.*`.

## Changes made at build time

The tarballs stay as published; `build_ocio.rs` changes its unpacked copy
(under `OUT_DIR`):

1. `src/OpenColorIO/transforms/FileTransform.cpp`:
   `Platform::filenameToUTF(filepath)` gets `.c_str()` where it opens an
   `std::ifstream`. On Windows it is a `std::wstring`, which only MSVC's
   `ifstream` takes; libc++ (zig's, the Windows cross-build) takes a
   `const wchar_t*`. Same behaviour.
2. pystring has no CMake build of its own: OCIO's
   `share/cmake/projects/Buildpystring.cmake` is copied in as its
   `CMakeLists.txt`, as OCIO's installer does.

Build flags (not patches) where OCIO's own dependency installer goes wrong
outside its CI, which is why build_ocio.rs builds the dependencies itself
(`OCIO_INSTALL_EXT_PACKAGES=NONE`):

- minizip-ng: `MZ_ZLIB_FLAVOR=zlib` with our zlib, or a system zlib-ng's
  CMake package is found and the configure fails (seen on Arch).
- zlib: `ZLIB_BUILD_TESTING=OFF`, `ZLIB_BUILD_SHARED=OFF` (its tests don't
  link under zig for Windows; OCIO's step that aliases the static library
  assumes MSVC's file names).
