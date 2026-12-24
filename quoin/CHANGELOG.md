# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
## [0.4.0] - 2026-12-24

### Bug Fixes
- update rust crate gpui-rsx to 0.18.0 by @renovate[bot] ([6651898](https://github.com/elcoosp/quoin/commit/66518986d63c84fdf835669053af728f89326288))
- default gpui engine; normalize generated spans at boundary by @elcoosp ([d1987f7](https://github.com/elcoosp/quoin/commit/d1987f78b47bd284cb894d922496945276a4da6c))
- build on official gpui 0.3.0 via gpui-kit main; drop accidental submodule by @elcoosp ([0b439ab](https://github.com/elcoosp/quoin/commit/0b439ab866a306b1de3503e0c30db0b6fb7095fc))
- re-export Input, InputState, QuoinClosureTableDelegate from quoin facade by @elcoosp ([7226394](https://github.com/elcoosp/quoin/commit/7226394328929c15c9fee3f3241ed6550733a868))
- add gpui-util dep and TryFutureExt import to counter-gpui example by @elcoosp ([b911601](https://github.com/elcoosp/quoin/commit/b911601f725f152fd7a63207f6a801105f0c1238))
- re-export QuoinInputManager/Table/ScrollManager from quoin facade by @elcoosp ([e970b90](https://github.com/elcoosp/quoin/commit/e970b9026028d549fd898685e14e59862fd8f24c))
- update rust crate gpui-rsx to 0.14.0 by @renovate[bot] in [#88](https://github.com/elcoosp/quoin/pull/88) ([587e567](https://github.com/elcoosp/quoin/commit/587e567e64675a7eeceb3d1277f08eabc1481cc3))
- bump gpui-pre to 0.3.14 and resolve IntoElement conflicts by @elcoosp ([c9263d1](https://github.com/elcoosp/quoin/commit/c9263d13c40ccbcdbbaafd4cc10a19efe91563cc))
- update rust crate gpui-rsx to 0.12.0 by @renovate[bot] in [#36](https://github.com/elcoosp/quoin/pull/36) ([27ba829](https://github.com/elcoosp/quoin/commit/27ba8290cceb9fd5f3f1d31fa46d03ed47faab02))
- update rust crate gpui to v0.3.12 by @renovate[bot] in [#30](https://github.com/elcoosp/quoin/pull/30) ([213b69d](https://github.com/elcoosp/quoin/commit/213b69da6dd809d51872d62a5feabc674fea045a))
- quoin macro dioxus by @elcoosp ([9c8940c](https://github.com/elcoosp/quoin/commit/9c8940cb5fb254dbde7bb7845eaf05b61af7ca16))
- working mini devtools by @elcoosp ([6bc8f19](https://github.com/elcoosp/quoin/commit/6bc8f19ffb5fc764e075485e28149812e2ad85e7))
- near working macro with gap close by @elcoosp ([7746f19](https://github.com/elcoosp/quoin/commit/7746f19aa4ab1f5a4a5c888a9de36b0d2685eec2))
- ucp rewowrking by @elcoosp ([1e63ff4](https://github.com/elcoosp/quoin/commit/1e63ff4d9bb4ec7c09ab52fb600460e57814ce91))
- doc module signal by @elcoosp ([d1f1b6e](https://github.com/elcoosp/quoin/commit/d1f1b6e530fa681abe5b8197b335181bd9cfd62c))
- build example dioxus by @elcoosp ([91ad136](https://github.com/elcoosp/quoin/commit/91ad1363db3fb33b65818050abf7b30a241d6f4c))
- clippy by @elcoosp ([f2509f7](https://github.com/elcoosp/quoin/commit/f2509f7c0aa0c393e7734eb519818820cd7b9e9b))

### Documentation
- add Vercel documentation link to Cargo.toml by @elcoosp ([65a7312](https://github.com/elcoosp/quoin/commit/65a731230cf3db2b64de685c2dc0ad1d5ec3d39e))
- note the sibling-checkout floem-shadcn path by @elcoosp ([d899c52](https://github.com/elcoosp/quoin/commit/d899c52f953a650d68d1aa256b8b3cf52e5d4a5a))
- readme by @elcoosp ([62e07c7](https://github.com/elcoosp/quoin/commit/62e07c7a4028eb2f7791fc3c8fc61171b16171ac))
- add doc to quoin by @elcoosp ([2746acf](https://github.com/elcoosp/quoin/commit/2746acf436e1e366d8ab7b776512454b23a6b509))
- readme by @elcoosp ([02f8361](https://github.com/elcoosp/quoin/commit/02f83612af6717970c324abc915a7bce631111cf))

### Features
- testing infra by @elcoosp ([23bde2a](https://github.com/elcoosp/quoin/commit/23bde2a59a03c06423d0aeba6e4b7bdcd9a9c2e6))
- replace gpui-component with gpui-kit, eliminate gpui-pre by @elcoosp ([e4edf57](https://github.com/elcoosp/quoin/commit/e4edf57f9cc24d3e4b37147d68c2b7fc4c1d5ae3))
- migrate gpui-pre to official gpui 0.3.0 crate by @elcoosp ([c6882a9](https://github.com/elcoosp/quoin/commit/c6882a94d6bc51aaddbfb1f9fb02ea74d7331be7))
- add gpui-fast as mutually exclusive framework feature by @elcoosp ([5db134f](https://github.com/elcoosp/quoin/commit/5db134ff7b023991e46ef2fff507b3bdc35aa95f))
- keys { .. } goes native on the web backends ([#35](https://github.com/elcoosp/quoin/pull/35)) by @elcoosp in [#35](https://github.com/elcoosp/quoin/pull/35) ([62a0719](https://github.com/elcoosp/quoin/commit/62a07192d10c221951def4ee2b2effc937cc15ad))
- one-flag floem-shadcn feature by @elcoosp ([5ea24a5](https://github.com/elcoosp/quoin/commit/5ea24a58880df63a8c3d7e56ab33cb9e4baf7e0d))
- imply gpui-rsx-classes via gpui feature by @elcoosp ([4cfdb2a](https://github.com/elcoosp/quoin/commit/4cfdb2a7435d8542761507d688635174aba263f7))
- re-export gpui-rsx macros as rsx escape hatch by @elcoosp ([d759806](https://github.com/elcoosp/quoin/commit/d7598063da8a06a8a6550d20eb284c7ce5548c61))
- re-export the Floem effect and keys modules under unambiguous names by @elcoosp ([fb2177c](https://github.com/elcoosp/quoin/commit/fb2177cc8073f4e794ce28be3ab69b2c3609c1a8))
- wire floem/xilem features + theme re-exports by @elcoosp ([7ed3040](https://github.com/elcoosp/quoin/commit/7ed3040e8ed47a7374918c2e7f53206ec414bedb))
- expand prelude with Phase 1.5 core exports by @elcoosp ([f7ca55c](https://github.com/elcoosp/quoin/commit/f7ca55cac650e62e5b7ab862485e19e768163f42))
- re-export testkit and devtools crates by @elcoosp ([e3e158b](https://github.com/elcoosp/quoin/commit/e3e158b66ae3c6429fea4957cb31591637586844))
- mutable signal by @elcoosp ([2bdf6d3](https://github.com/elcoosp/quoin/commit/2bdf6d39719ca1c220a147895255848aba584ba2))
- chunk 1 by @elcoosp ([d22dee4](https://github.com/elcoosp/quoin/commit/d22dee4e3fdab5aed6cedbbc690548c1901a98fb))

### Miscellaneous
- update deps by @elcoosp ([97b87d8](https://github.com/elcoosp/quoin/commit/97b87d8fb05abd56ff719522db99c01d0c689b80))
- inject precisely curated keywords for crates.io by @elcoosp ([8722cab](https://github.com/elcoosp/quoin/commit/8722cab4895292fb33f6f96a707b25a9abb9c7c2))
- fmt by @elcoosp ([cdec62c](https://github.com/elcoosp/quoin/commit/cdec62ca16ea8d7e20c820c0161a383e184a3f4c))
- align optional gpui package dependencies keys by @elcoosp ([ad4752b](https://github.com/elcoosp/quoin/commit/ad4752bcf9c4c066a55cc0676c467661c42ca294))
- use workspace metadata and update description by @elcoosp ([01b8414](https://github.com/elcoosp/quoin/commit/01b84141564ba118349f62b432bc6112ddce4e79))
- fmt & fix conformance by @elcoosp ([ce96175](https://github.com/elcoosp/quoin/commit/ce96175eb7fe35e7b264ebabf3b993e318d219b2))
- use edition 2024 by @elcoosp ([c18acfb](https://github.com/elcoosp/quoin/commit/c18acfb6f58778b342241de1db66e8fc0114ca57))
- scaffold quoin-macros and add read!/action! macros by @elcoosp ([2bf5c0b](https://github.com/elcoosp/quoin/commit/2bf5c0b3e21f854fb08d8f675792ed6869df77d8))
- scaffold quoin-macros and add read!/action! macros by @elcoosp ([3fcba94](https://github.com/elcoosp/quoin/commit/3fcba945faca7a02a96474ddf25290cd16d5d321))

### Refactor
- re-export core effect modules and Xilem effect facades by @elcoosp ([440feda](https://github.com/elcoosp/quoin/commit/440fedaf6da7fe3e58984f5c281da1c178127156))
- expose testkit and devtools modules by short names by @elcoosp ([6c3be19](https://github.com/elcoosp/quoin/commit/6c3be19536780b31ff6f0bb559202d2824ebf4b9))

### Testing
- working leptos tests by @elcoosp ([916ccf5](https://github.com/elcoosp/quoin/commit/916ccf55ab2a3bf16ff8aaec4cdb6345df3c60f4))
- leptos macro pass by @elcoosp ([57998e4](https://github.com/elcoosp/quoin/commit/57998e41c6254d8fde67f26e78a8fea9841fbd73))
- conformance by @elcoosp ([4d9368e](https://github.com/elcoosp/quoin/commit/4d9368e5912f052cbb51be5fb452a045d5e0feaf))

### build
- add rsx escape hatch and engine feature by @elcoosp ([8c9ed29](https://github.com/elcoosp/quoin/commit/8c9ed29d8e6d4a941653450921c758c6d2a59afe))
- inherit workspace lints by @elcoosp ([08dd9b4](https://github.com/elcoosp/quoin/commit/08dd9b4fda964b35aca3e8adf7e4105a64b5967f))
- expose testkit and devtools as optional features by @elcoosp ([60068da](https://github.com/elcoosp/quoin/commit/60068da95060aec24b1b4ec7be9bdd8d0291112d))

### style
- normalize rustfmt formatting across the workspace by @elcoosp ([06f03bc](https://github.com/elcoosp/quoin/commit/06f03bcaff88f970fa6448cfa50887be88108053))
- format rsx feature re-exports onto a single line by @elcoosp ([9b3a1c9](https://github.com/elcoosp/quoin/commit/9b3a1c9c23f440a3140d959605447e872db1af7c))
**Full Changelog**: https://github.com/elcoosp/quoin/releases/tag/v0.4.0
