---
id: A-147
type: decider
titre: "Valider la suppression des compilations et le dédoublonnage d’artifacts"
statut: fait
cree: 2026-11-21
par: agent
fait: 2026-11-21
---

Inventaire du 21 novembre 2026. Branche fabboard/artifacts-2026-11-21, issue de main à 3eef3ab. Dépôt propre au début de l’analyse. artifacts occupe environ 6,9 Gio. Rien n’avait encore été supprimé ni remplacé au moment de cet inventaire. La préférence de suppression directe sans Corbeille est conservée, et l’utilisateur a ensuite approuvé cette liste précise par « oui je valide ».

L’utilisateur demande de supprimer les doublons et tout ce qui n’est pas indispensable. La proposition retire les compilations de laboratoire reconstruisibles et les copies de données identiques, tout en conservant les modèles, rapports et témoins uniques nécessaires aux validations et à la reprise. Elle ne promet pas de réduire artifacts aux seuls fichiers nécessaires au lancement du bureau.

## A — Compilations de laboratoire reconstruisibles

214 fichiers, 115671040 octets alloués (environ 110.3 Mio). Chaque fichier est un exécutable ou une archive de compilation identifié par son en-tête. Une source voisine ou versionnée existe et reste conservée ; aucune référence au chemin exact du binaire n’a été trouvée dans les sources, tests, scripts et documents suivis. Coût : recompiler ce programme de laboratoire avant de le rejouer, potentiellement plusieurs minutes ; les anciennes conditions de compilation restent à relire dans les sources et journaux. Aucune promesse d’identité binaire après recompilation.

| Fichier à supprimer directement | Source conservée | Taille allouée | SHA-256 avant retrait |
| --- | --- | ---: | --- |
| `artifacts/f1-core/libfabstep_core.rlib` | `crates/fabstep-core/Cargo.toml` | 26955776 | `7e62d2e5d0ba2deed9c3c6aa5268f24e2091ded40769b7a79d50e897e598682d` |
| `artifacts/f1-core/probe` | `artifacts/f1-core/probe.rs` | 4526080 | `a85ed6cce264939cfac9f32acedb1c286eeea8b7898df62e59a1c54f64f2b499` |
| `artifacts/dg-next/cad-draft/native_harness` | `artifacts/dg-next/cad-draft/native_harness.cpp` | 405504 | `1bebba7ac39387c75af29109be363e03b98dabe1e13fbbfe2157eb2f7622d19e` |
| `artifacts/r087-core/check` | `artifacts/r087-core/check.rs` | 6946816 | `8d0c27bed672f82acafc510f45697c77239803da308e616a328a0d1207b662d4` |
| `artifacts/dxf2-diagnosis/ellipse-fixture` | `artifacts/dxf2-diagnosis/ellipse-fixture.cpp` | 106496 | `47dada61fb153ff91d20fd76f83b0c6ac2799e17e87d2715078cdb6700eee3ad` |
| `artifacts/dxf2-diagnosis/seams` | `artifacts/dxf2-diagnosis/seams.cpp` | 978944 | `786caccc6f14d06e577a46be7885ef6d64d1a62cf47368a8ad8e0cab961c107c` |
| `artifacts/smooth-revolution-lab/qualify-smooth-revolution` | `scripts/qualify-smooth-revolution.cpp` | 122880 | `8a8d685370965a4dd3a63452227f711ae3c94ced22c9af83f7f380f9f17d8337` |
| `artifacts/r085-lettering/34/qualify-flange-lettering` | `scripts/qualify-flange-lettering.cpp` | 163840 | `b80313000116666a0d47aac20499dc32ca8abab939517fc1f2481abafa4683dc` |
| `artifacts/r085-lettering/42-input/qualify-flange-bores` | `scripts/qualify-flange-bores.cpp` | 122880 | `1d6df2f0cf64e7383f39207c17ae1e1e3dbb08663bdd646c7cb7fc273756433c` |
| `artifacts/r085-lettering/42-oriented/qualify-flange-lettering` | `scripts/qualify-flange-lettering.cpp` | 163840 | `861623d5827faf151073b67842bf3b4a69ccf8532b5d4d9b75fe439300fed33b` |
| `artifacts/r085-lettering/42/qualify-flange-lettering` | `scripts/qualify-flange-lettering.cpp` | 163840 | `b80313000116666a0d47aac20499dc32ca8abab939517fc1f2481abafa4683dc` |
| `artifacts/r085-lettering/37/qualify-flange-lettering` | `scripts/qualify-flange-lettering.cpp` | 163840 | `b80313000116666a0d47aac20499dc32ca8abab939517fc1f2481abafa4683dc` |
| `artifacts/r090-native-probe/production` | `artifacts/r090-native-probe/production.cpp` | 729088 | `5b9f1ad9e75fab7eb7b80da55bfcf10eb3e77add0d3028e5818a54e297093da6` |
| `artifacts/r090-native-probe/probe` | `artifacts/r090-native-probe/probe.cpp` | 192512 | `e4fbec2339e5589807a45787bd2e67023e4e833be9d761dc21b14e09bcdf815a` |
| `artifacts/cross-drill-lab/qualify-cross-drill` | `scripts/qualify-cross-drill.cpp` | 237568 | `2fee308cb03a854f91b9db92983230adc43202ecb68c7112ecf36cd8c12a40e5` |
| `artifacts/audit-03/atlas-weight-probe` | `artifacts/audit-03/atlas-weight-probe.cpp` | 4034560 | `6e347059f6e8ce1a1e494c168abdcc24451a5df23acded8723ffc4950d30d12a` |
| `artifacts/atlas-interference/qualify-atlas-arc-law` | `scripts/qualify-atlas-arc-law.cpp` | 122880 | `710387698b594174f60eb8b506b8504561f5e73a59dfd90c11ecb0fe5f800798` |
| `artifacts/atlas-interference/qualify-atlas-interference` | `scripts/qualify-atlas-interference.cpp` | 217088 | `96eeba38bb76bc7acbd630b1a1fe272e135e634fde6eaa1f16a0e5539ac3ef4f` |
| `artifacts/atlas-interference/qualify-atlas-triangle-mesh` | `scripts/qualify-atlas-triangle-mesh.cpp` | 143360 | `4ee8f314c80e9095bbc0c4fa946e000e76db34a15d7ecad8278190291e8ea225` |
| `artifacts/atlas-interference/qualify-atlas-triangle` | `scripts/qualify-atlas-triangle.cpp` | 167936 | `5a3576005797ccbb98f992e785130cd096f8dcdbacb38e13aaf21e21d4ff9cc0` |
| `artifacts/geometry-run/toric-debug` | `artifacts/geometry-run/toric-debug.cpp` | 139264 | `9de2089e8f582b960ee1dd0f5e4914814c498b7c4982c846477fd6b2b9998f7d` |
| `artifacts/geometry-run/height-core-probe` | `artifacts/geometry-run/height-core-probe.rs` | 2117632 | `200ce99f63c721250a5a0ecbc56cad6522783675d763a9c934201d888348fb26` |
| `artifacts/geometry-run/toric-file-probe` | `artifacts/geometry-run/toric-file-probe.cpp` | 90112 | `f524f8bbe44c9d12fd60f0fb8c7f07797015171a78c69f0dddf53bd5c89aff4c` |
| `artifacts/geometry-run/toric-stats-new/qualify-trim-face-mesh` | `scripts/qualify-trim-face-mesh.cpp` | 880640 | `e3ec69a8a379925ef46ce61a70c05b937674e3b2f233b19f5c1cddc7d4fa6220` |
| `artifacts/geometry-run/route-export/qualify-trim-face-mesh` | `scripts/qualify-trim-face-mesh.cpp` | 880640 | `b0e4162b4f68fa54dd1a6446b6b1aac526921ab846668ad878095aed5f876074` |
| `artifacts/geometry-run/cache-review/qualify-trim-edge-cache` | `scripts/qualify-trim-edge-cache.cpp` | 114688 | `e14d7fd6e982cd9d7f0ee8d637e4a84889a7118e7fd04bd1467f00037179fe93` |
| `artifacts/geometry-run/route-review/qualify-trim-face-mesh` | `scripts/qualify-trim-face-mesh.cpp` | 880640 | `2b15aae2582cc924d30fa274a91a7a633059049736dce864b4990093ccf4cedc` |
| `artifacts/geometry-run/flange/canonical-stats` | `artifacts/geometry-run/flange/canonical-stats.cpp` | 880640 | `febf1c509ee1d202c76d56e93ea46e9040e6692432f08b580db85d3eba9dd69f` |
| `artifacts/geometry-run/flange/canonical-probe` | `artifacts/geometry-run/flange/canonical-probe.cpp` | 880640 | `c16eeb2d8e6c814bcac7e0f6e931a18c783a0db1478d4b260db3441209fff239` |
| `artifacts/geometry-run/flange/fan-reasons` | `artifacts/geometry-run/flange/fan-reasons.cpp` | 802816 | `b31de21b9823f873c9a070b8f0cf73d2964b4b3b2c064ff7bff602e4ce2fbf85` |
| `artifacts/geometry-run/flange/fan-reasons-2` | `artifacts/geometry-run/flange/fan-reasons-2.cpp` | 802816 | `2506909e68e95657bbddaf320af4f080b82b6aa052ebd84dccec065511c3729d` |
| `artifacts/geometry-run/flange/strict-step-edge` | `artifacts/geometry-run/flange/strict-step-edge.cpp` | 94208 | `ce117cf4f1a5f2100ddcd09cd1697150e60e9dbdb37f3ebb84bfeaa206584434` |
| `artifacts/geometry-run/flange/measure-transfer-bbox` | `artifacts/geometry-run/flange/measure-transfer-bbox.cpp` | 49152 | `08ae5ab12b8c7a123972ad43f50ddb3cdf36c12040aab5c7b52124c2d390d2a5` |
| `artifacts/geometry-run/flange/measure-transfer` | `artifacts/geometry-run/flange/measure-transfer.cpp` | 45056 | `4f0a1a5e8aa24ff9b47a4ec4a7553ece856bc7553c45270561c38f4475a7f4b0` |
| `artifacts/geometry-run/flange/qualify-flange-residual` | `scripts/qualify-flange-residual.cpp` | 212992 | `a53dfdaf1eba6ddc30e981b907af657e58249ca115c4b54d1212d2bfc8d9c69b` |
| `artifacts/geometry-run/flange/hermite-qualified` | `artifacts/geometry-run/flange/hermite-qualified.cpp` | 880640 | `b6af152dfa7f5c869d686f469d45c8e13badb7e58159a292ddded83f7119c2ef` |
| `artifacts/geometry-run/flange/fan-plan` | `artifacts/geometry-run/flange/fan-plan.cpp` | 819200 | `42baada272d64be78e62686f28d69a78bdc852efedc03ce7489a3ff57c60ca88` |
| `artifacts/geometry-run/flange/common-anchored` | `artifacts/geometry-run/flange/common-anchored.cpp` | 208896 | `917f2b34b32b2cc37dd12759d3911a9a2af48f2b6ea93c85658105b4e380eecf` |
| `artifacts/geometry-run/flange/strict` | `artifacts/geometry-run/flange/strict.cpp` | 90112 | `418c8edc3e1176b8bc394db419f8e8ed88d1a96a2baf552d7e644ea471ecb51a` |
| `artifacts/geometry-run/flange/align-model` | `artifacts/geometry-run/flange/align-model.cpp` | 98304 | `9c9cfa28249c9651315b088143b332ea38f35a2830e028f035b1c2fef0a0e7b2` |
| `artifacts/geometry-run/flange/all-anchored` | `artifacts/geometry-run/flange/all-anchored.cpp` | 192512 | `ae575d01756961637975fc955a9e00f64afeabedc2d070977d9d47278d5c0c96` |
| `artifacts/geometry-run/flange/strict-metric` | `artifacts/geometry-run/flange/strict-metric.cpp` | 90112 | `1d62f93f5c743b8fc524ef0a5d63d8fc33c0abc78d4a52b566431ed3f08d1352` |
| `artifacts/geometry-run/flange/public-atlas-shared/qualify-flange-residual` | `scripts/qualify-flange-residual.cpp` | 208896 | `1d9588d1916de70df23e1d256efdbe9d78463939cd86642b11a87837d695d63e` |
| `artifacts/geometry-run/flange/public-final/qualify-flange-residual` | `scripts/qualify-flange-residual.cpp` | 192512 | `ee3898b36b50213fd5f340049270862c0ab7eb58e8ef513e99f86bcf842fd3a9` |
| `artifacts/geometry-run/flange/public-review/qualify-flange-residual` | `scripts/qualify-flange-residual.cpp` | 208896 | `12dbbb6c0613b928b12d3327c32fd67774581222b8ba25214b07209c8739a43e` |
| `artifacts/geometry-run/flange/checkpoint-final/qualify-flange-residual` | `scripts/qualify-flange-residual.cpp` | 208896 | `12dbbb6c0613b928b12d3327c32fd67774581222b8ba25214b07209c8739a43e` |
| `artifacts/r076-f0/qualify-cross-drill` | `scripts/qualify-cross-drill.cpp` | 237568 | `40d2195fdb0d9f18d0a2b4bf3d2ca321601dcf16e10fd6afd6f049ad36c15f10` |
| `artifacts/r076-f0/inspect/qualify-cross-drill` | `scripts/qualify-cross-drill.cpp` | 135168 | `6cf577758afc6d0dcc5aaad06d240d3a83de5b28d1f3c7d01096e03266db5146` |
| `artifacts/r085-reprise/integration/native/qualify-atlas-interference` | `scripts/qualify-atlas-interference.cpp` | 176128 | `721006bdb0d514fc2f6447f59c95e10cf3037fd030fbe6852dcdf9e561545509` |
| `artifacts/r085-reprise/integration/native/qualify-atlas-triangle` | `scripts/qualify-atlas-triangle.cpp` | 122880 | `24b5d38fd429d532ccbe43ec0efc3b12557f0cecd016e8f35d25e82267ac447f` |
| `artifacts/r085-reprise/source/full` | `artifacts/r085-reprise/source/full.cpp` | 86016 | `742da7449f3559def966931d04e405ce2fb677baebcd9ef37eccfa44385cb9a0` |
| `artifacts/r085-reprise/source/pairs` | `artifacts/r085-reprise/source/pairs.cpp` | 94208 | `fb9690cfa66b85024863f9d4813200997be5440308bf9788815b7e617953c44e` |
| `artifacts/r085-reprise/source/map-regular` | `artifacts/r085-reprise/source/map-regular.cpp` | 86016 | `6a8616ff2ed5df8841662facd76957ab6a093813af92201ce65a8af0b8d0ec23` |
| `artifacts/r085-reprise/source/seam` | `artifacts/r085-reprise/source/seam.cpp` | 69632 | `5b2cbbb1addd307baa987a237d5fdfaadc5e120fe8cb3489f5b6b233e4c2e2aa` |
| `artifacts/r085-reprise/source/map` | `artifacts/r085-reprise/source/map.cpp` | 86016 | `fd04d9860e681812d4026bd9424147b2cacf030d09f0f16a1b339fd7103c2210` |
| `artifacts/r085-reprise/source/all-rims` | `artifacts/r085-reprise/source/all-rims.cpp` | 65536 | `933ed2dc51705764ead560a4d50d5d81bbded3270894f969f7c4cfd280eda79a` |
| `artifacts/r085-reprise/source/regular` | `artifacts/r085-reprise/source/regular.cpp` | 114688 | `b9e59682e163ecd6fd877455ba8ce4d7dc8f5a9dbe1018b4ebb3f15c64a01936` |
| `artifacts/r085-reprise/cost/torus-witness` | `artifacts/r085-reprise/cost/torus-witness.cpp` | 196608 | `133e6332499a9e62f3d714c241430d54827b299d3290e548c6dd6ba32a011424` |
| `artifacts/r085-reprise/cost/torus-plan` | `artifacts/r085-reprise/cost/torus-plan.cpp` | 118784 | `3ede1404979d1f8802e3489952cf5eaddba6ee67cba9afe2e95f3ab1e312dc69` |
| `artifacts/r085-reprise/cost/spatial` | `artifacts/r085-reprise/cost/spatial.cpp` | 126976 | `33e8bc59b5905b058852472c0f466ec6c6af7f96d5d6fa5ff4a99be5eafd3951` |
| `artifacts/r085-reprise/fan/signature` | `artifacts/r085-reprise/fan/signature.cpp` | 86016 | `f77a81d09dfa598430df4adabeb3e945d9602d7cc657f1a53660c121eab4684f` |
| `artifacts/r085-reprise/fan/round` | `artifacts/r085-reprise/fan/round.cpp` | 155648 | `8f7f2f6303e1d868deb028d0c4ecfec4711e485f1c9111f79db24bbd66eb0157` |
| `artifacts/r085-reprise/fan/probe` | `artifacts/r085-reprise/fan/probe.cpp` | 139264 | `919458f00043553806f2a5f8638de041eaf8a6bf484b6170d1587a01935e6159` |
| `artifacts/argon/occt/bench` | `artifacts/argon/occt/bench.cpp` | 180224 | `45e480392aaa7f5dead7686fbcb29312ebf1ec7ee1ccacfaec5ef4cf9821bcea` |
| `artifacts/argon/occt/explain/groups` | `artifacts/argon/occt/explain/groups.cpp` | 69632 | `1176b41150fc52e2ce11c19002509338caeb29689ca8bb6a44f68c12e5a05548` |
| `artifacts/argon/occt/explain/pair` | `artifacts/argon/occt/explain/pair.cpp` | 90112 | `ac163270435fee029e2d0f30645d7fd7fc2921b1d4c13a901df9b4b7d9c39886` |
| `artifacts/argon/occt/native/target` | `artifacts/argon/occt/native/target.cpp` | 90112 | `8ad1bcbf02dc44484999a40d035fdf68984092480b47ed9b41f27116793d854a` |
| `artifacts/argon/occt/native/map` | `artifacts/argon/occt/native/map.cpp` | 86016 | `a8154863a4bde300ba7f8efb57b2da22804aa712c70a34f13c2185846bc016f8` |
| `artifacts/argon/occt/public/qualify-atlas-interference` | `scripts/qualify-atlas-interference.cpp` | 176128 | `721006bdb0d514fc2f6447f59c95e10cf3037fd030fbe6852dcdf9e561545509` |
| `artifacts/argon/occt/review/pairs` | `artifacts/argon/occt/review/pairs.cpp` | 40960 | `f9db9cc8291e806f87e356d23d7dd1ed09bc145aaa8be257cab270199c7b0357` |
| `artifacts/argon/occt/review/qualify-atlas-interference` | `scripts/qualify-atlas-interference.cpp` | 176128 | `721006bdb0d514fc2f6447f59c95e10cf3037fd030fbe6852dcdf9e561545509` |
| `artifacts/m5/native-probe/probe` | `artifacts/m5/native-probe/probe.cpp` | 499712 | `bfb369fc5e4dc2933c49a174eb9250b62e7cd80b5f44f4d646e8700d0cd3dd90` |
| `artifacts/r091-cad/readback` | `artifacts/r091-cad/readback.cpp` | 196608 | `f6a863507dff2503fe5407ee31beaf93943edb0d624c375724a8a8540140f061` |
| `artifacts/r085-native/qualify-torus-sectors` | `scripts/qualify-torus-sectors.cpp` | 122880 | `54317a59cec58feeec64c35cc7d0a636e93eda641626bb356effae545504addf` |
| `artifacts/r085-native/pierced-side/qualify-shared-tori` | `scripts/qualify-shared-tori.cpp` | 299008 | `493f0318425a22a14ba84a8059d2804eb37a5b9d0701803e7d2a2871336c7291` |
| `artifacts/r085-native/shared-tori/qualify-shared-tori` | `scripts/qualify-shared-tori.cpp` | 258048 | `4d8444e263028a90a00b7d43b187a2be98c4dbc77765f11315ee42180943ffd3` |
| `artifacts/r085-native/belt/qualify-shared-tori` | `scripts/qualify-shared-tori.cpp` | 258048 | `4d8444e263028a90a00b7d43b187a2be98c4dbc77765f11315ee42180943ffd3` |
| `artifacts/r085-native/side-planes/qualify-shared-tori` | `scripts/qualify-shared-tori.cpp` | 258048 | `4d8444e263028a90a00b7d43b187a2be98c4dbc77765f11315ee42180943ffd3` |
| `artifacts/r085-native/upper-tubes/qualify-shared-tori` | `scripts/qualify-shared-tori.cpp` | 258048 | `4d8444e263028a90a00b7d43b187a2be98c4dbc77765f11315ee42180943ffd3` |
| `artifacts/r085-native/base-flanks/qualify-shared-tori` | `scripts/qualify-shared-tori.cpp` | 258048 | `4d8444e263028a90a00b7d43b187a2be98c4dbc77765f11315ee42180943ffd3` |
| `artifacts/r085-native/long-flanks/qualify-shared-tori` | `scripts/qualify-shared-tori.cpp` | 299008 | `493f0318425a22a14ba84a8059d2804eb37a5b9d0701803e7d2a2871336c7291` |
| `artifacts/r085-native/open-chain/qualify-open-torus-chain` | `scripts/qualify-open-torus-chain.cpp` | 122880 | `875af3de8dc3edb1ecb86f5f160545ccc11fd08c842dba4840fbdea6e826f830` |
| `artifacts/r085-native/base/qualify-shared-tori` | `scripts/qualify-shared-tori.cpp` | 258048 | `4d8444e263028a90a00b7d43b187a2be98c4dbc77765f11315ee42180943ffd3` |
| `artifacts/r130/standard/qualify-atlas-arc-law` | `scripts/qualify-atlas-arc-law.cpp` | 122880 | `710387698b594174f60eb8b506b8504561f5e73a59dfd90c11ecb0fe5f800798` |
| `artifacts/r130/standard/qualify-atlas-interference` | `scripts/qualify-atlas-interference.cpp` | 217088 | `222f58d4eed6f45dbff9c46520696a7cac2c38e62c5bdadfd31986e968bae57a` |
| `artifacts/r130/standard/qualify-atlas-triangle-mesh` | `scripts/qualify-atlas-triangle-mesh.cpp` | 143360 | `4ee8f314c80e9095bbc0c4fa946e000e76db34a15d7ecad8278190291e8ea225` |
| `artifacts/r130/standard/qualify-atlas-triangle` | `scripts/qualify-atlas-triangle.cpp` | 167936 | `5a3576005797ccbb98f992e785130cd096f8dcdbacb38e13aaf21e21d4ff9cc0` |
| `artifacts/g-next/core-check/libfabstep_core.rlib` | `crates/fabstep-core/Cargo.toml` | 26173440 | `ca9087907d239909e245571406e89ba3f41fcf7d2b4a7c2cbe1c03c3dcff45a7` |
| `artifacts/r085-suite/candidate/native/qualify-atlas-interference` | `scripts/qualify-atlas-interference.cpp` | 196608 | `9c1cb85cea7b049f822ba8e26a2706ccec3e9cb2f3e1f120af75c3788daeb90a` |
| `artifacts/r085-suite/candidate/native/qualify-atlas-triangle` | `scripts/qualify-atlas-triangle.cpp` | 122880 | `24b5d38fd429d532ccbe43ec0efc3b12557f0cecd016e8f35d25e82267ac447f` |
| `artifacts/r085-suite/orientation/proved` | `artifacts/r085-suite/orientation/proved.cpp` | 122880 | `2973e07f5e36115109a2c0bdf08ed240640966fd286f0fa4ebe4119c9ed86fec` |
| `artifacts/r085-suite/orientation/face` | `artifacts/r085-suite/orientation/face.cpp` | 94208 | `724827c252214c023e6fd65668e93c3e485595bf9d5f7916d935f12c2a6a3dc3` |
| `artifacts/r085-suite/orientation/scan` | `artifacts/r085-suite/orientation/scan.cpp` | 90112 | `12f066046ad655accc7708deea11e654eda8a41ac1684c50557a155f25ea4e5a` |
| `artifacts/r085-suite/orientation/public` | `artifacts/r085-suite/orientation/public.cpp` | 94208 | `efe9a6738552415e0f250c780a14b18a8dbdb41597418057a3484be6587fb4ca` |
| `artifacts/r085-suite/orientation/fix` | `artifacts/r085-suite/orientation/fix.cpp` | 102400 | `858c58580255b2b29be7e1ea362c3d49fcd014a470bab1c5ee298ad2fd804476` |
| `artifacts/r085-suite/orientation/product/qualify-atlas-arc-law` | `scripts/qualify-atlas-arc-law.cpp` | 122880 | `710387698b594174f60eb8b506b8504561f5e73a59dfd90c11ecb0fe5f800798` |
| `artifacts/r085-suite/orientation/product/qualify-atlas-interference` | `scripts/qualify-atlas-interference.cpp` | 196608 | `9c1cb85cea7b049f822ba8e26a2706ccec3e9cb2f3e1f120af75c3788daeb90a` |
| `artifacts/r085-suite/orientation/product/qualify-atlas-triangle-mesh` | `scripts/qualify-atlas-triangle-mesh.cpp` | 143360 | `4ee8f314c80e9095bbc0c4fa946e000e76db34a15d7ecad8278190291e8ea225` |
| `artifacts/r085-suite/orientation/product/qualify-atlas-triangle` | `scripts/qualify-atlas-triangle.cpp` | 167936 | `5a3576005797ccbb98f992e785130cd096f8dcdbacb38e13aaf21e21d4ff9cc0` |
| `artifacts/r085-suite/full/classify` | `artifacts/r085-suite/full/classify.cpp` | 61440 | `3e27f3ad7557b5e308d22ec3348a02026264042c086406dff729ec6eacfb2625` |
| `artifacts/r085-suite/full/cmpcheck` | `artifacts/r085-suite/full/cmpcheck.cpp` | 118784 | `f5c47413a5ab4748b2ab52b4942e5df2af74f40ef87ff0e407e1eb763451a0cb` |
| `artifacts/r085-suite/full/groupcmp2` | `artifacts/r085-suite/full/groupcmp2.cpp` | 122880 | `21ff923c642a4e8599bfc3c69faccbcb243fe2c80395a6e664fa76bb72363cc2` |
| `artifacts/r085-suite/full/torus-plan` | `artifacts/r085-suite/full/torus-plan.cpp` | 139264 | `386f5a0f5bfc1620b99a1ccb6b44becc706d4cadb74cc8f61348337d57b63c80` |
| `artifacts/r085-suite/full/reviewcorner` | `artifacts/r085-suite/full/reviewcorner.cpp` | 36864 | `722d44eaf68ae9095f560d039d38e81e21d70e87d36fe4db9e0387e777852784` |
| `artifacts/r085-suite/full/uv2witness` | `artifacts/r085-suite/full/uv2witness.cpp` | 122880 | `20a28fddf453b2df6e4964d6ff4dc60c95dfd27110dbfd9899b25f991bf320c8` |
| `artifacts/r085-suite/full/scan` | `artifacts/r085-suite/full/scan.cpp` | 94208 | `4e598c8862a73670adee77221789836aad6280b686e14e0ff78ccd1973bab8d0` |
| `artifacts/r085-suite/full/diagnose` | `artifacts/r085-suite/full/diagnose.cpp` | 94208 | `086ac090356b85e9a623f42f2dc5b2f22a260082f060270bbac88f19ea2202e0` |
| `artifacts/r085-suite/full/writer` | `artifacts/r085-suite/full/writer.cpp` | 106496 | `d3ed259017d12fbbb1d49d5d528bdfb83eda2faa814fb722900267882fcfd36d` |
| `artifacts/r085-suite/full/inventory` | `artifacts/r085-suite/full/inventory.cpp` | 139264 | `b83a8065eb5b3fa71b8d7de2fd8b2b9591faca26348e69bc785dc7f5d98e6b1c` |
| `artifacts/r085-suite/full/inventory2` | `artifacts/r085-suite/full/inventory2.cpp` | 139264 | `051c1e018cb5f3222cf08b7d9e5cf506d6228fb23b455439475c3ca01cc312f2` |
| `artifacts/r085-suite/full/groupcmp` | `artifacts/r085-suite/full/groupcmp.cpp` | 118784 | `d5719abdb4cfb5260f12615aca838e71734313603d55411d30cc2978031619dd` |
| `artifacts/r085-suite/full/recheck` | `artifacts/r085-suite/full/recheck.cpp` | 86016 | `b34eb4bd378de3c5d50bf0e28a1badf7755dc149f49ce0561c0f4ce208622dcb` |
| `artifacts/r085-suite/triangle-mesh/count` | `artifacts/r085-suite/triangle-mesh/count.cpp` | 1110016 | `12ec8187e34ba17c9c0bc879a9c292e6892f7cf9fd2eda14805133bcf733b36f` |
| `artifacts/r085-suite/triangle-mesh/seam` | `artifacts/r085-suite/triangle-mesh/seam.cpp` | 69632 | `68cb4ddaa96cbd48ef7c177503b3eed084c852a2fc92b0130c950a9be1e3d69a` |
| `artifacts/r085-suite/triangle-mesh/normal` | `artifacts/r085-suite/triangle-mesh/normal.cpp` | 1110016 | `7fdc22af87c34a78c867c90637845b5baa1fb2bf549e3e60325604e19bea7829` |
| `artifacts/r085-suite/triangle-mesh/normals` | `artifacts/r085-suite/triangle-mesh/normals.cpp` | 86016 | `a8953e711ef20d296823cad6f24db9aac2605344d0a676b4f3f9e2ba3caab1d3` |
| `artifacts/r085-suite/triangle-mesh/public-new/qualify-atlas-interference` | `scripts/qualify-atlas-interference.cpp` | 196608 | `9c1cb85cea7b049f822ba8e26a2706ccec3e9cb2f3e1f120af75c3788daeb90a` |
| `artifacts/r085-suite/triangle-mesh/public-new/qualify-atlas-triangle-mesh` | `scripts/qualify-atlas-triangle-mesh.cpp` | 143360 | `9d12510764e2b3a7c837baf7dd291c90e4e81ba3503a8d97c0b1781ace98609f` |
| `artifacts/r085-suite/triangle-mesh/public-new/qualify-atlas-triangle` | `scripts/qualify-atlas-triangle.cpp` | 167936 | `5a3576005797ccbb98f992e785130cd096f8dcdbacb38e13aaf21e21d4ff9cc0` |
| `artifacts/r085-suite/triangle-mesh/public-end/qualify-atlas-interference` | `scripts/qualify-atlas-interference.cpp` | 196608 | `9c1cb85cea7b049f822ba8e26a2706ccec3e9cb2f3e1f120af75c3788daeb90a` |
| `artifacts/r085-suite/triangle-mesh/public-end/qualify-atlas-triangle-mesh` | `scripts/qualify-atlas-triangle-mesh.cpp` | 143360 | `4ee8f314c80e9095bbc0c4fa946e000e76db34a15d7ecad8278190291e8ea225` |
| `artifacts/r085-suite/triangle-mesh/public-end/qualify-atlas-triangle` | `scripts/qualify-atlas-triangle.cpp` | 167936 | `5a3576005797ccbb98f992e785130cd096f8dcdbacb38e13aaf21e21d4ff9cc0` |
| `artifacts/r085-suite/torus-mesh/inspect` | `artifacts/r085-suite/torus-mesh/inspect.cpp` | 69632 | `78121202f5b2b4eeeb97869b28ff6c5202b671b8b1de28005ae2b369b60981a0` |
| `artifacts/r085-suite/direct/check` | `artifacts/r085-suite/direct/check.cpp` | 73728 | `d17e74d9ebe889dd157365309bf815e200746117c3b0fb4965ac45aeb0e27b74` |
| `artifacts/r085-suite/qa-corners/qualify-atlas-interference` | `scripts/qualify-atlas-interference.cpp` | 196608 | `9c1cb85cea7b049f822ba8e26a2706ccec3e9cb2f3e1f120af75c3788daeb90a` |
| `artifacts/r085-suite/qa-corners/qualify-atlas-triangle` | `scripts/qualify-atlas-triangle.cpp` | 167936 | `5a3576005797ccbb98f992e785130cd096f8dcdbacb38e13aaf21e21d4ff9cc0` |
| `artifacts/r085-suite/qa/qualify-atlas-interference` | `scripts/qualify-atlas-interference.cpp` | 196608 | `9c1cb85cea7b049f822ba8e26a2706ccec3e9cb2f3e1f120af75c3788daeb90a` |
| `artifacts/r085-suite/qa/qualify-atlas-triangle` | `scripts/qualify-atlas-triangle.cpp` | 122880 | `24b5d38fd429d532ccbe43ec0efc3b12557f0cecd016e8f35d25e82267ac447f` |
| `artifacts/r085-suite/downstream/proof` | `artifacts/r085-suite/downstream/proof.cpp` | 167936 | `9da1b6e5d00e980930b10eb9ccd70cc04aa9fdfe3d3b069f0327710204b78496` |
| `artifacts/r085-suite/downstream/witness` | `artifacts/r085-suite/downstream/witness.cpp` | 122880 | `0d43245a6f770cdfdadc611df055b2607240d8daab1f3ad3d1a55f314047b973` |
| `artifacts/r085-suite/downstream/witness3` | `artifacts/r085-suite/downstream/witness3.cpp` | 122880 | `0205fec7dc6b1534e9aef7253bdf4d0ef63a303fb304718b8b3384b94bc4ede2` |
| `artifacts/r085-suite/downstream/witness4` | `artifacts/r085-suite/downstream/witness4.cpp` | 122880 | `133e929194e740e8fb6335d088dd34b395b9fbafebe258f1aeafaa5272e4e17b` |
| `artifacts/r085-suite/downstream/witness2` | `artifacts/r085-suite/downstream/witness2.cpp` | 122880 | `9ae08210feef9a2190b2b69024a526a7ba98fc7f8b79d305116b8f235326e2a4` |
| `artifacts/r085-suite/downstream/iso` | `artifacts/r085-suite/downstream/iso.cpp` | 114688 | `279bdc394012297015e79493cab2a43c031b7e4a84f0141eb154788062191a43` |
| `artifacts/r085-suite/downstream/fallback` | `artifacts/r085-suite/downstream/fallback.cpp` | 167936 | `14a34e9cabf47e9ccbe2ffb77be7fcf9583607294612e8ca5bfe25db071f1722` |
| `artifacts/r085-suite/downstream/domain` | `artifacts/r085-suite/downstream/domain.cpp` | 114688 | `0c7cab597bde3224eb56f5b3c2dfc36ca91e06aef74e77ae16ecf7cca514a3dd` |
| `artifacts/r085-suite/downstream/product/qualify-atlas-interference` | `scripts/qualify-atlas-interference.cpp` | 196608 | `9c1cb85cea7b049f822ba8e26a2706ccec3e9cb2f3e1f120af75c3788daeb90a` |
| `artifacts/r085-suite/downstream/product/qualify-atlas-triangle-mesh` | `scripts/qualify-atlas-triangle-mesh.cpp` | 143360 | `9d12510764e2b3a7c837baf7dd291c90e4e81ba3503a8d97c0b1781ace98609f` |
| `artifacts/r085-suite/downstream/product/qualify-atlas-triangle` | `scripts/qualify-atlas-triangle.cpp` | 167936 | `5a3576005797ccbb98f992e785130cd096f8dcdbacb38e13aaf21e21d4ff9cc0` |
| `artifacts/r085-suite/review/numerical` | `artifacts/r085-suite/review/numerical.cpp` | 86016 | `159348cfb84dba79755b08bf87b91791ad5393dc6411c22af8cbd5a696237786` |
| `artifacts/r085-suite/review/probe` | `artifacts/r085-suite/review/probe.cpp` | 94208 | `31a5edff39d08e565294cb88a69856a88bf87cfab98af5516fddddcc5ad64eb3` |
| `artifacts/r085-suite/compare/candidate` | `artifacts/r085-suite/compare/candidate.cpp` | 90112 | `648a55f6ebf016d71d6e8107d8e55efedd0a1a5728fc8f2255d020f140221588` |
| `artifacts/r085-suite/compare/lab` | `artifacts/r085-suite/compare/lab.cpp` | 94208 | `c7f3c3d217b37a182e230347e395f26cacbe8798318f9b0fc77621f141478dc3` |
| `artifacts/r085-suite/qa-shipped/qualify-atlas-interference` | `scripts/qualify-atlas-interference.cpp` | 196608 | `9c1cb85cea7b049f822ba8e26a2706ccec3e9cb2f3e1f120af75c3788daeb90a` |
| `artifacts/r085-suite/qa-shipped/qualify-atlas-triangle-mesh` | `scripts/qualify-atlas-triangle-mesh.cpp` | 143360 | `4ee8f314c80e9095bbc0c4fa946e000e76db34a15d7ecad8278190291e8ea225` |
| `artifacts/r085-suite/qa-shipped/qualify-atlas-triangle` | `scripts/qualify-atlas-triangle.cpp` | 167936 | `5a3576005797ccbb98f992e785130cd096f8dcdbacb38e13aaf21e21d4ff9cc0` |
| `artifacts/r085-suite/transfer-proof/diagnose` | `artifacts/r085-suite/transfer-proof/diagnose.cpp` | 1093632 | `8a6c96ef5be3c378738b00ad4b6c8c79b3b534b28b6d404fda8e4480d3791c59` |
| `artifacts/r085-suite/transfer-proof/local` | `artifacts/r085-suite/transfer-proof/local.cpp` | 98304 | `7c340581f4380dac3a7ff95e8493efae98eb20a45a56e7e5b3c01c432651a0fa` |
| `artifacts/r085-suite/transfer-proof/history` | `artifacts/r085-suite/transfer-proof/history.cpp` | 1077248 | `935589e25b90caeecc8c658d5c7cd2c58deb70b24f51a351df40dd5a14e551b8` |
| `artifacts/r085-suite/transfer-proof/pair` | `artifacts/r085-suite/transfer-proof/pair.cpp` | 1073152 | `8db7f17f03c9911a90e9bd8e82d103cff259a5bb6d1da05db26b57104ecb6012` |
| `artifacts/r085-suite/transfer-proof/families` | `artifacts/r085-suite/transfer-proof/families.cpp` | 61440 | `d9af34c746103b196eca1e4d5f69f4078e903afd5b632b487bbe2e8d985be848` |
| `artifacts/r085-suite/isolated-torus/review-short` | `artifacts/r085-suite/isolated-torus/review-short.cpp` | 131072 | `11a4237e9e763ead195147bd9f57acc3d4eb747b96912dca0bea0bb43d0f0ae1` |
| `artifacts/r085-suite/isolated-torus/test` | `artifacts/r085-suite/isolated-torus/test.cpp` | 131072 | `ec4f9d2861d2275bc21c37ac34d9d9758f814b1e73f7e7311845bb48be96d0c5` |
| `artifacts/r085-suite/qa-latest/qualify-atlas-interference` | `scripts/qualify-atlas-interference.cpp` | 196608 | `9c1cb85cea7b049f822ba8e26a2706ccec3e9cb2f3e1f120af75c3788daeb90a` |
| `artifacts/r085-suite/qa-latest/qualify-atlas-triangle` | `scripts/qualify-atlas-triangle.cpp` | 147456 | `822460822ead99c0351bbd0e2e4a9b3ef416950365043203604b826ff265a2fb` |
| `artifacts/r085-suite/qa-arc/qualify-atlas-arc-law` | `scripts/qualify-atlas-arc-law.cpp` | 122880 | `710387698b594174f60eb8b506b8504561f5e73a59dfd90c11ecb0fe5f800798` |
| `artifacts/r085-suite/qa-arc/qualify-atlas-interference` | `scripts/qualify-atlas-interference.cpp` | 196608 | `9c1cb85cea7b049f822ba8e26a2706ccec3e9cb2f3e1f120af75c3788daeb90a` |
| `artifacts/r085-suite/qa-arc/qualify-atlas-triangle-mesh` | `scripts/qualify-atlas-triangle-mesh.cpp` | 143360 | `4ee8f314c80e9095bbc0c4fa946e000e76db34a15d7ecad8278190291e8ea225` |
| `artifacts/r085-suite/qa-arc/qualify-atlas-triangle` | `scripts/qualify-atlas-triangle.cpp` | 167936 | `5a3576005797ccbb98f992e785130cd096f8dcdbacb38e13aaf21e21d4ff9cc0` |
| `artifacts/r085-suite/fans/scan` | `artifacts/r085-suite/fans/scan.cpp` | 69632 | `58da5c544c94a9b12dd69a1270c4877824a7d3747a1547bbc3cdeaba59db30ef` |
| `artifacts/r085-suite/repair/search2` | `artifacts/r085-suite/repair/search2.cpp` | 102400 | `f86391dcb7e938967e5baa94a45ae85f3220b180390c49a85bead3f482318121` |
| `artifacts/r085-suite/repair/search` | `artifacts/r085-suite/repair/search.cpp` | 102400 | `b7a72c1ed7981d24b615e39ef66ed4828698e90c548f3e0b9d035f0b8c2a9e9b` |
| `artifacts/r085-suite/repair/transplant` | `artifacts/r085-suite/repair/transplant.cpp` | 61440 | `073ebfa5883b50fa8937210a2b0b95bf418dfa768e9eed5e1b403cb9f8c75c87` |
| `artifacts/r085-suite/repair/regular` | `artifacts/r085-suite/repair/regular.cpp` | 98304 | `4a66b8e8a9c274059a68f2eeab376c417f236de0176c95ba153863ce3f29f517` |
| `artifacts/r085-suite/repair/probe` | `artifacts/r085-suite/repair/probe.cpp` | 118784 | `ef3cc96bb6f077e2735c3541bfa676f58a6496376e5490032a229c451ef36318` |
| `artifacts/r085-suite/repair/public-qualify/qualify-atlas-interference` | `scripts/qualify-atlas-interference.cpp` | 196608 | `9c1cb85cea7b049f822ba8e26a2706ccec3e9cb2f3e1f120af75c3788daeb90a` |
| `artifacts/r085-suite/repair/public-qualify/qualify-atlas-triangle` | `scripts/qualify-atlas-triangle.cpp` | 147456 | `822460822ead99c0351bbd0e2e4a9b3ef416950365043203604b826ff265a2fb` |
| `artifacts/r085-next/release-check/native/pierced-side/qualify-shared-tori` | `scripts/qualify-shared-tori.cpp` | 299008 | `493f0318425a22a14ba84a8059d2804eb37a5b9d0701803e7d2a2871336c7291` |
| `artifacts/r085-next/release-check/native/long-flanks/qualify-shared-tori` | `scripts/qualify-shared-tori.cpp` | 299008 | `493f0318425a22a14ba84a8059d2804eb37a5b9d0701803e7d2a2871336c7291` |
| `artifacts/r085-next/release-check/trim-triangles/qualify-flange-trim-triangles` | `scripts/qualify-flange-trim-triangles.cpp` | 143360 | `0d31de9ae607b4cd36f3181fca3e6cf3a8302a7ca6e9e78768d90df86f1946df` |
| `artifacts/r085-next/release-check/shoulder-shell/qualify-flange-shoulders` | `scripts/qualify-flange-shoulders.cpp` | 147456 | `4bc65dc8ed5e31e91646e5a2853b99f9d6a7ab8364ebd81f21110bf1410b0a62` |
| `artifacts/r085-next/release-check/bore-shell/qualify-flange-bores` | `scripts/qualify-flange-bores.cpp` | 143360 | `0f59c72065289ed09f5ba81d87a0d10791bb2daebc5d35f3e5aadd0db5a3ae0b` |
| `artifacts/r085-next/release-check/frontier/qualify-flange-lettering` | `scripts/qualify-flange-lettering.cpp` | 204800 | `71238f7c2f5fe8e62968555637ef8afc76a9f0c8403c13936c48159cabbdc80a` |
| `artifacts/r085-next/release-check/final/qualify-flange-lettering` | `scripts/qualify-flange-lettering.cpp` | 204800 | `71238f7c2f5fe8e62968555637ef8afc76a9f0c8403c13936c48159cabbdc80a` |
| `artifacts/r085-next/release-check/rail-shell/qualify-flange-rail-ends` | `scripts/qualify-flange-rail-ends.cpp` | 180224 | `cf9259ce8ffafa0ca327e057c8d8711731347494ef74b2e18160e641600d62bf` |
| `artifacts/r085-next/ruled/probe` | `artifacts/r085-next/ruled/probe.cpp` | 102400 | `c08a59aae3dba9b4a92115a2f08918e25d30f8ac274fbb4d5edaf323a0de538b` |
| `artifacts/r085-next/trim-join/qualify-flange-trim-triangles` | `scripts/qualify-flange-trim-triangles.cpp` | 192512 | `bf9d6f4684e4040076f102fddf92a4341703475a4a7fb5d4dc81238b4302067e` |
| `artifacts/r085-next/trim-join/join` | `artifacts/r085-next/trim-join/join.cpp` | 151552 | `7b7f801c01f6a881eeef7ac09ac95064604e6dd2e9cb07219a5729a3f8915600` |
| `artifacts/r085-next/trim-join/frontier/qualify-flange-lettering` | `scripts/qualify-flange-lettering.cpp` | 204800 | `81c91b0ea24e2bcddc230a855a7c24e2adaca01d9f04eb5c39e66b000c413815` |
| `artifacts/r085-next/verified/native/pierced-side/qualify-shared-tori` | `scripts/qualify-shared-tori.cpp` | 299008 | `493f0318425a22a14ba84a8059d2804eb37a5b9d0701803e7d2a2871336c7291` |
| `artifacts/r085-next/verified/native/long-flanks/qualify-shared-tori` | `scripts/qualify-shared-tori.cpp` | 299008 | `493f0318425a22a14ba84a8059d2804eb37a5b9d0701803e7d2a2871336c7291` |
| `artifacts/r085-next/verified/shoulder-shell/qualify-flange-shoulders` | `scripts/qualify-flange-shoulders.cpp` | 147456 | `4bc65dc8ed5e31e91646e5a2853b99f9d6a7ab8364ebd81f21110bf1410b0a62` |
| `artifacts/r085-next/verified/bore-shell/qualify-flange-bores` | `scripts/qualify-flange-bores.cpp` | 143360 | `0f59c72065289ed09f5ba81d87a0d10791bb2daebc5d35f3e5aadd0db5a3ae0b` |
| `artifacts/r085-next/verified/frontier/qualify-flange-lettering` | `scripts/qualify-flange-lettering.cpp` | 204800 | `71238f7c2f5fe8e62968555637ef8afc76a9f0c8403c13936c48159cabbdc80a` |
| `artifacts/r085-next/verified/final/qualify-flange-lettering` | `scripts/qualify-flange-lettering.cpp` | 204800 | `71238f7c2f5fe8e62968555637ef8afc76a9f0c8403c13936c48159cabbdc80a` |
| `artifacts/r085-next/verified/rail-shell/qualify-flange-rail-ends` | `scripts/qualify-flange-rail-ends.cpp` | 180224 | `cf9259ce8ffafa0ca327e057c8d8711731347494ef74b2e18160e641600d62bf` |
| `artifacts/r085-next/shoulder-native/qualify-flange-shoulders` | `scripts/qualify-flange-shoulders.cpp` | 147456 | `4bc65dc8ed5e31e91646e5a2853b99f9d6a7ab8364ebd81f21110bf1410b0a62` |
| `artifacts/r085-next/combined-final/qualify-flange-lettering` | `scripts/qualify-flange-lettering.cpp` | 163840 | `861623d5827faf151073b67842bf3b4a69ccf8532b5d4d9b75fe439300fed33b` |
| `artifacts/r085-next/last-frontier/qualify-flange-lettering` | `scripts/qualify-flange-lettering.cpp` | 204800 | `98c051673225e2833eb425783025500607e3133eb38ba63031d5d26da7ed2fae` |
| `artifacts/r085-next/frontier/qualify-flange-lettering` | `scripts/qualify-flange-lettering.cpp` | 204800 | `963d5aa47157ff5d1efe9306779eb65df21a20da752627e374dd09efd7766efe` |
| `artifacts/r085-next/triangles-native/qualify-flange-trim-triangles` | `scripts/qualify-flange-trim-triangles.cpp` | 192512 | `bf9d6f4684e4040076f102fddf92a4341703475a4a7fb5d4dc81238b4302067e` |
| `artifacts/r085-next/replay/native/pierced-side/qualify-shared-tori` | `scripts/qualify-shared-tori.cpp` | 299008 | `493f0318425a22a14ba84a8059d2804eb37a5b9d0701803e7d2a2871336c7291` |
| `artifacts/r085-next/replay/native/long-flanks/qualify-shared-tori` | `scripts/qualify-shared-tori.cpp` | 299008 | `493f0318425a22a14ba84a8059d2804eb37a5b9d0701803e7d2a2871336c7291` |
| `artifacts/r085-next/replay/shoulder-shell/qualify-flange-shoulders` | `scripts/qualify-flange-shoulders.cpp` | 147456 | `4bc65dc8ed5e31e91646e5a2853b99f9d6a7ab8364ebd81f21110bf1410b0a62` |
| `artifacts/r085-next/replay/bore-shell/qualify-flange-bores` | `scripts/qualify-flange-bores.cpp` | 143360 | `0f59c72065289ed09f5ba81d87a0d10791bb2daebc5d35f3e5aadd0db5a3ae0b` |
| `artifacts/r085-next/replay/final/qualify-flange-lettering` | `scripts/qualify-flange-lettering.cpp` | 204800 | `364aa7283181b3d15339813c7fe0be8204777476afb4810dfb5447d71d73edcd` |
| `artifacts/r085-next/combined-replay/qualify-flange-lettering` | `scripts/qualify-flange-lettering.cpp` | 204800 | `963d5aa47157ff5d1efe9306779eb65df21a20da752627e374dd09efd7766efe` |
| `artifacts/r085-v1210-final/native/pierced-side/qualify-shared-tori` | `scripts/qualify-shared-tori.cpp` | 299008 | `493f0318425a22a14ba84a8059d2804eb37a5b9d0701803e7d2a2871336c7291` |
| `artifacts/r085-v1210-final/native/long-flanks/qualify-shared-tori` | `scripts/qualify-shared-tori.cpp` | 299008 | `493f0318425a22a14ba84a8059d2804eb37a5b9d0701803e7d2a2871336c7291` |
| `artifacts/r085-v1210-final/trim-shell/qualify-flange-trim-triangles` | `scripts/qualify-flange-trim-triangles.cpp` | 192512 | `f7813bf95e62de96723b6de709a0133e0e90d33af0573d040a61321631b8d672` |
| `artifacts/r085-v1210-final/trim-triangles/qualify-flange-trim-triangles` | `scripts/qualify-flange-trim-triangles.cpp` | 192512 | `f7813bf95e62de96723b6de709a0133e0e90d33af0573d040a61321631b8d672` |
| `artifacts/r085-v1210-final/trim-frontier/qualify-flange-lettering` | `scripts/qualify-flange-lettering.cpp` | 204800 | `81c91b0ea24e2bcddc230a855a7c24e2adaca01d9f04eb5c39e66b000c413815` |
| `artifacts/r085-v1210-final/shoulder-shell/qualify-flange-shoulders` | `scripts/qualify-flange-shoulders.cpp` | 147456 | `4bc65dc8ed5e31e91646e5a2853b99f9d6a7ab8364ebd81f21110bf1410b0a62` |
| `artifacts/r085-v1210-final/bore-shell/qualify-flange-bores` | `scripts/qualify-flange-bores.cpp` | 143360 | `0f59c72065289ed09f5ba81d87a0d10791bb2daebc5d35f3e5aadd0db5a3ae0b` |
| `artifacts/r085-v1210-final/frontier/qualify-flange-lettering` | `scripts/qualify-flange-lettering.cpp` | 204800 | `81c91b0ea24e2bcddc230a855a7c24e2adaca01d9f04eb5c39e66b000c413815` |
| `artifacts/r085-v1210-final/final/qualify-flange-lettering` | `scripts/qualify-flange-lettering.cpp` | 204800 | `81c91b0ea24e2bcddc230a855a7c24e2adaca01d9f04eb5c39e66b000c413815` |
| `artifacts/r085-v1210-final/rail-shell/qualify-flange-rail-ends` | `scripts/qualify-flange-rail-ends.cpp` | 180224 | `726aeb44a942395c534214372dc57d8a73e4e2e89b3674590c3b636639409332` |
| `artifacts/local-blends-lab/qualify-local-blends` | `scripts/qualify-local-blends.cpp` | 143360 | `7259517bfaa3ab8db6ac40f72349512a20a20ebeb180ae3fc9ea32b336e9c9b6` |
| `artifacts/neon-cad/occt-arguments` | `artifacts/neon-cad/occt-arguments.cpp` | 45056 | `f7cbe5bfe07f27caa6ce1879ecabe6f33bb2608a6000b61ecdf4aa95fa4f674d` |
| `artifacts/neon-cad/interference/qualify-atlas-interference` | `scripts/qualify-atlas-interference.cpp` | 176128 | `7b11414a49bd518067f110c14d5b690406da9f44620c9df948e982a125275d73` |
| `artifacts/r085-bores/recheck-native/qualify-flange-bores` | `scripts/qualify-flange-bores.cpp` | 143360 | `0f59c72065289ed09f5ba81d87a0d10791bb2daebc5d35f3e5aadd0db5a3ae0b` |
| `artifacts/r085-bores/native/qualify-flange-bores` | `scripts/qualify-flange-bores.cpp` | 122880 | `1d6df2f0cf64e7383f39207c17ae1e1e3dbb08663bdd646c7cb7fc273756433c` |
| `artifacts/r085-bores/shoulder-native/qualify-flange-bores` | `scripts/qualify-flange-bores.cpp` | 143360 | `0f59c72065289ed09f5ba81d87a0d10791bb2daebc5d35f3e5aadd0db5a3ae0b` |
| `artifacts/r085-bores/ends-native/qualify-flange-rail-ends` | `scripts/qualify-flange-rail-ends.cpp` | 180224 | `cf9259ce8ffafa0ca327e057c8d8711731347494ef74b2e18160e641600d62bf` |

## B — Copies identiques à remplacer par des liens

106 copies dans 38 groupes. Gain estimé : 1389981696 octets alloués (environ 1.29 Gio), en comptant une seule fois chaque inode et sans promettre de gain pour les liens physiques restant ailleurs. Les liens symboliques relatifs préservent les anciens chemins des rapports et scripts ; les données de chaque groupe ne restent stockées qu’à l’emplacement original indiqué. Les fichiers de moins de 1 Mio et les liens physiques qui partagent déjà les données sont laissés en place. Les empreintes SHA-256 de l’original et des copies doivent être revérifiées avant toute modification.


Les liens sont des alias : écrire à travers l’un d’eux modifierait l’exemplaire commun. Pour rejouer une expérience qui produit de nouveaux fichiers, utiliser un nouveau dossier de sortie, comme le permet scripts/qualify-flange-replay.sh, au lieu d’écraser ces témoins historiques. Les applications et les paquets sont exclus de toute mise en lien.

| Copie dont les données seront supprimées | Original conservé, cible du lien | Taille du contenu | SHA-256 commun |
| --- | --- | ---: | --- |
| `artifacts/r085-suite/latest/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/r085-suite/arc-job/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/r092/after-flansch/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/r092/final-flansch/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/r093/final-flansch/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/r092/before-flansch/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/r085-suite/final-job/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/r085-suite/shipped-job/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/r085-suite/package-arc-job/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/r089-integrated/worker-flansch/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/r090/packaged-flansch-tmhpf2p9/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/geometry-run/flange-worker-vvkkmirh/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/geometry-run/flange-hermite-u_47mm8a/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/r089-integrated/final-worker-flansch/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/argon/occt/native/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/r085-suite/capture/arc/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/r085-suite/capture/before/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/r085-suite/capture/latest/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/argon/parallel-worker/flansch/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/r085-suite/transfer-proof/job/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/r085-reprise/integration/flansch/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/r085-suite/transfer-proof/job-relief/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/r085-suite/transfer-proof/job-control/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/r085-reprise/integration/flansch-final/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/r085-suite/transfer-proof/job-corrected/source.stl` | `artifacts/r085-suite/helper/source.stl` | 27008584 | `4f45d5b4740bdbed1f6709a38785e2d997571861c28d4fc26d9402da151a4302` |
| `artifacts/c1b-integration/occt-version-tests` | `artifacts/g1/occt-version-tests` | 1085760 | `16c0c60f397cd5969b391c54e2521aa69c6a37936c0d5aac9bcf5f7b8af92ab2` |
| `artifacts/argon/parallel-worker/source/fixtures/m6a_rounded_box.stl` | `artifacts/audit-neon/legacy-cli/fixtures/m6a_rounded_box.stl` | 1435084 | `82bbe1ab60674ebf4f662c26b9b3eb3336f4fe1ddc29e91fd4251a9b6cc28306` |
| `artifacts/geometry-run/ramp-release-4orh6xch/report.json` | `artifacts/geometry-run/ramp-debug-b3ilzsd8/report.json` | 33402531 | `26a488becf1b5dc425464df9c0a2d667b575b35287cb2786bb32aa97c040feed` |
| `artifacts/audit-neon/worker-report/v1/report.json` | `artifacts/geometry-run/ramp-debug-b3ilzsd8/report.json` | 33402531 | `26a488becf1b5dc425464df9c0a2d667b575b35287cb2786bb32aa97c040feed` |
| `artifacts/geometry-run/ramp-debug-b3ilzsd8/source.stl` | `artifacts/geometry-run/public-refined-ramp.stl` | 9734784 | `1eeb712a4971ced2e13d884058483c80bc9dcc1bc6f1de039ed40d6d267c073c` |
| `artifacts/geometry-run/ramp-release-4orh6xch/source.stl` | `artifacts/geometry-run/public-refined-ramp.stl` | 9734784 | `1eeb712a4971ced2e13d884058483c80bc9dcc1bc6f1de039ed40d6d267c073c` |
| `artifacts/geometry-run/refined-worker-ga_4rfu4/source.stl` | `artifacts/geometry-run/public-refined-ramp.stl` | 9734784 | `1eeb712a4971ced2e13d884058483c80bc9dcc1bc6f1de039ed40d6d267c073c` |
| `artifacts/geometry-run/integrated-worker-9aeu913e/source.stl` | `artifacts/geometry-run/public-refined-ramp.stl` | 9734784 | `1eeb712a4971ced2e13d884058483c80bc9dcc1bc6f1de039ed40d6d267c073c` |
| `artifacts/argon/worker/after/source.stl` | `artifacts/geometry-run/public-refined-ramp.stl` | 9734784 | `1eeb712a4971ced2e13d884058483c80bc9dcc1bc6f1de039ed40d6d267c073c` |
| `artifacts/argon/worker/before/source.stl` | `artifacts/geometry-run/public-refined-ramp.stl` | 9734784 | `1eeb712a4971ced2e13d884058483c80bc9dcc1bc6f1de039ed40d6d267c073c` |
| `artifacts/argon/parallel-worker/rampe/source.stl` | `artifacts/geometry-run/public-refined-ramp.stl` | 9734784 | `1eeb712a4971ced2e13d884058483c80bc9dcc1bc6f1de039ed40d6d267c073c` |
| `artifacts/audit-neon/worker-report/v1/source.stl` | `artifacts/geometry-run/public-refined-ramp.stl` | 9734784 | `1eeb712a4971ced2e13d884058483c80bc9dcc1bc6f1de039ed40d6d267c073c` |
| `artifacts/audit-neon/worker-report/v2/source.stl` | `artifacts/geometry-run/public-refined-ramp.stl` | 9734784 | `1eeb712a4971ced2e13d884058483c80bc9dcc1bc6f1de039ed40d6d267c073c` |
| `artifacts/r085-base/replay/patches.tsv` | `artifacts/r085-base/final/patches.tsv` | 2509411 | `5ddcb2891396f2103a7fe5e0687177360199cb5a9360612704be7ac9d423a12e` |
| `artifacts/r085-base/assembly/patches.tsv` | `artifacts/r085-base/final/patches.tsv` | 2509411 | `5ddcb2891396f2103a7fe5e0687177360199cb5a9360612704be7ac9d423a12e` |
| `artifacts/r085-base/complete/patches.tsv` | `artifacts/r085-base/final/patches.tsv` | 2509411 | `5ddcb2891396f2103a7fe5e0687177360199cb5a9360612704be7ac9d423a12e` |
| `artifacts/r085-base/reproduction/assembly/patches.tsv` | `artifacts/r085-base/final/patches.tsv` | 2509411 | `5ddcb2891396f2103a7fe5e0687177360199cb5a9360612704be7ac9d423a12e` |
| `artifacts/r085-base/reproduction/verified/patches.tsv` | `artifacts/r085-base/final/patches.tsv` | 2509411 | `5ddcb2891396f2103a7fe5e0687177360199cb5a9360612704be7ac9d423a12e` |
| `artifacts/r085-bores/source/owners.bin` | `artifacts/r085-base/owners/owners.bin` | 2160680 | `3f558f16c1cfff2deb1bbe71cf5271cffe0f7f709736e3a4efc2b26f04ab0eb2` |
| `artifacts/r085-v1210-final/source/owners.bin` | `artifacts/r085-base/owners/owners.bin` | 2160680 | `3f558f16c1cfff2deb1bbe71cf5271cffe0f7f709736e3a4efc2b26f04ab0eb2` |
| `artifacts/r085-next/replay/source/owners.bin` | `artifacts/r085-base/owners/owners.bin` | 2160680 | `3f558f16c1cfff2deb1bbe71cf5271cffe0f7f709736e3a4efc2b26f04ab0eb2` |
| `artifacts/r085-next/verified/source/owners.bin` | `artifacts/r085-base/owners/owners.bin` | 2160680 | `3f558f16c1cfff2deb1bbe71cf5271cffe0f7f709736e3a4efc2b26f04ab0eb2` |
| `artifacts/r085-base/reproduction/source/owners.bin` | `artifacts/r085-base/owners/owners.bin` | 2160680 | `3f558f16c1cfff2deb1bbe71cf5271cffe0f7f709736e3a4efc2b26f04ab0eb2` |
| `artifacts/r085-next/release-check/source/owners.bin` | `artifacts/r085-base/owners/owners.bin` | 2160680 | `3f558f16c1cfff2deb1bbe71cf5271cffe0f7f709736e3a4efc2b26f04ab0eb2` |
| `artifacts/geometry-run/flange/direct7/torus-owner-by-stl-triangle.bin` | `artifacts/geometry-run/probe-stock-final/torus-owner-by-stl-triangle.bin` | 2160680 | `f0b233d12fd5514408ed72b1773473c60d7ec93e61a6d171f9339c6221fbfa7c` |
| `artifacts/r080/replay/planes-3deg.bin` | `artifacts/r080/planes-3deg.bin` | 21242592 | `df44f229b7d47d483e21ef7321710e67633d8aad23f1868d27953966f1ec818c` |
| `artifacts/r085-source/seams/planes-3deg.bin` | `artifacts/r080/planes-3deg.bin` | 21242592 | `df44f229b7d47d483e21ef7321710e67633d8aad23f1868d27953966f1ec818c` |
| `artifacts/r085-v1210-final/source/planes-3deg.bin` | `artifacts/r080/planes-3deg.bin` | 21242592 | `df44f229b7d47d483e21ef7321710e67633d8aad23f1868d27953966f1ec818c` |
| `artifacts/r085-next/replay/source/planes-3deg.bin` | `artifacts/r080/planes-3deg.bin` | 21242592 | `df44f229b7d47d483e21ef7321710e67633d8aad23f1868d27953966f1ec818c` |
| `artifacts/r085-next/verified/source/planes-3deg.bin` | `artifacts/r080/planes-3deg.bin` | 21242592 | `df44f229b7d47d483e21ef7321710e67633d8aad23f1868d27953966f1ec818c` |
| `artifacts/r085-base/reproduction/source/planes-3deg.bin` | `artifacts/r080/planes-3deg.bin` | 21242592 | `df44f229b7d47d483e21ef7321710e67633d8aad23f1868d27953966f1ec818c` |
| `artifacts/r085-next/release-check/source/planes-3deg.bin` | `artifacts/r080/planes-3deg.bin` | 21242592 | `df44f229b7d47d483e21ef7321710e67633d8aad23f1868d27953966f1ec818c` |
| `artifacts/dxf2b/analysis-before.json` | `artifacts/dxf2b/analysis-after.json` | 1701244 | `fa9ae2b6a83346425650213b2bdcd2746551726984be59048b1a20d6a106aa93` |
| `artifacts/r093/review/after-cli` | `artifacts/r093/candidate-cli` | 17050872 | `e37c4310c99c660c93d68b6f479dea41839a2bd84837b72a710e3d0ce74845a8` |
| `artifacts/r092/validated-cli` | `artifacts/r093/before-cli` | 16865896 | `48f5d7ad2ca9edab369c4b662e0d80e6cacf454c31910dcaa320ef531a8e10fa` |
| `artifacts/geometry-run/public-worker-8tutjqzq/source.stl` | `artifacts/geometry-run/public-large-ramp.stl` | 12760784 | `0e2e9fc2cd9808bd5ca43d381c0b84e00160f49257b6e5ea6955e4106cc0accb` |
| `artifacts/geometry-run/flange/direct2/witness.txt` | `artifacts/geometry-run/probe-stock-final/witness.txt` | 29566370 | `eb733adabed71e0fbb9dfefeacf6105a5af75ee85a40dfa883be814d992d7868` |
| `artifacts/geometry-run/flange/direct7/witness.txt` | `artifacts/geometry-run/probe-stock-final/witness.txt` | 29566370 | `eb733adabed71e0fbb9dfefeacf6105a5af75ee85a40dfa883be814d992d7868` |
| `artifacts/geometry-run/flange/direct7/charts.txt` | `artifacts/geometry-run/probe-stock-final/charts.txt` | 4088755 | `7d097d5c844ffc5a34b822bc6b1c589c8efd1e7e6b595f0794cf7bf89eab202b` |
| `artifacts/geometry-run/flange/checkpoint-final/witness.txt` | `artifacts/geometry-run/flange/witness.txt` | 4274320 | `0b1b4b7ccd49295c8801e4fc33bf89ca68234ec206adb9687781364dfc310d4e` |
| `artifacts/geometry-run/flange/checkpoint-final/graph.txt` | `artifacts/geometry-run/flange/ruled-graph.txt` | 1499600 | `38eda10379b01d75d3402d5394e8064f82c64b22bea98f6fdf0d9473c5c5f491` |
| `artifacts/geometry-run/flange/direct7/hermite-mesh.bin` | `artifacts/geometry-run/flange/direct7/generic-mesh.bin` | 5392880 | `dc541ad99fa60839bf59d8bb7114572d5a8e265db8a35521617e43b7fd0c5e50` |
| `artifacts/geometry-run/rim-qualified/wide-fine.stl` | `artifacts/geometry-run/lips/wide-fine.stl` | 1500984 | `9b386e4360eb8a6baa4beb827b2915a43627ff82a3562661453eba6b748a35cc` |
| `artifacts/geometry-run/rim-qualified/small-fine.stl` | `artifacts/geometry-run/lips/small-fine.stl` | 1061884 | `75be0cc4450d5361ed56f4b7dceb826bc057be4afbecda09a8abea7cad6df7d7` |
| `artifacts/r092/current-cli` | `artifacts/r092/planar-cli` | 16841240 | `73e3b19bc5a2d90a2b61677ce059f8277155edf73839db6e304d2fc8eff793a6` |
| `artifacts/r085-reprise/integration/dense-reference/source.stl` | `artifacts/r085-reprise/integration/dense/source.stl` | 8342484 | `ecc6c1ff1604eeec30b7aee300be02c94bc76f31aa67824ce17b58dcfb7b9722` |
| `artifacts/r085-suite/public/tilted-reference/source.stl` | `artifacts/r085-suite/public/tilted-worker/source.stl` | 8342484 | `d392c5cc353dece7ca6f88fcb6e2c43443c6fce1a2537b3cbdaa1d2a6304852b` |
| `artifacts/r085-suite/capture/before/native.brep` | `artifacts/r085-reprise/source/flansch-regular.brep` | 41730308 | `e3186e3865d337b700c560854b7c4d4a2bc1d469c37c01da78f6fe349303304b` |
| `artifacts/m5/before-sphere-rim-axis/m5_rounded_mixed.stdout.json` | `artifacts/m5/final/m5_rounded_mixed.stdout.json` | 1331835 | `e68dee4548394f7d73c19b3fe495b5124e23b6e2de1a35d9ba8fecc3b8502b83` |
| `artifacts/r085-suite/compare/latest-reloaded-product` | `artifacts/r085-suite/compare/latest-reloaded-lab` | 1402512 | `94b4e16e899b24b08e9d6cf2209ee015dbe2429782fad0d2761a024f95c4a0e5` |
| `artifacts/r085-suite/full/arc/reloaded-lab` | `artifacts/r085-suite/compare/latest-reloaded-lab` | 1402512 | `94b4e16e899b24b08e9d6cf2209ee015dbe2429782fad0d2761a024f95c4a0e5` |
| `artifacts/r085-suite/full/arc/reloaded-product` | `artifacts/r085-suite/compare/latest-reloaded-lab` | 1402512 | `94b4e16e899b24b08e9d6cf2209ee015dbe2429782fad0d2761a024f95c4a0e5` |
| `artifacts/r085-suite/compare/latest-native-product` | `artifacts/r085-suite/compare/latest-native-lab` | 1403684 | `6e9c5960d2eb90b8d58537d89ac7773536d8186c1a14594202d2b88df636a0d8` |
| `artifacts/r085-suite/full/arc/native-lab` | `artifacts/r085-suite/compare/latest-native-lab` | 1403684 | `6e9c5960d2eb90b8d58537d89ac7773536d8186c1a14594202d2b88df636a0d8` |
| `artifacts/r085-suite/full/arc/native-product` | `artifacts/r085-suite/compare/latest-native-lab` | 1403684 | `6e9c5960d2eb90b8d58537d89ac7773536d8186c1a14594202d2b88df636a0d8` |
| `artifacts/r085-suite/compare/native-candidate` | `artifacts/r085-suite/compare/native-lab` | 1403684 | `9ff661484bb5ceeab467d0be2ddb47af929026d6e4b99ab3b6a6e8d78aa7e0d1` |
| `artifacts/r085-suite/transfer-proof/job-relief/reloaded.brep` | `artifacts/r085-suite/capture/latest/reloaded.brep` | 41353345 | `10bf1d56904f65feafa67c6c16f373769360d6e0d762e1868bcc124d7f89aa5b` |
| `artifacts/r085-suite/transfer-proof/job/native.brep` | `artifacts/r085-suite/capture/latest/native.brep` | 41734313 | `11cd496f89684587f258fc516c3f529e1ee3ea05c811ff4d2fb7d9171ed9314c` |
| `artifacts/r085-suite/transfer-proof/job-relief/native.brep` | `artifacts/r085-suite/capture/latest/native.brep` | 41734313 | `11cd496f89684587f258fc516c3f529e1ee3ea05c811ff4d2fb7d9171ed9314c` |
| `artifacts/r085-suite/compare/reload-candidate` | `artifacts/r085-suite/compare/reload-lab` | 1409662 | `7f3c4f6e820e55aada1a6e079e20a0d97aff470fb38de2827de88a4c0189435e` |
| `artifacts/r085-v1210-final/assembly/patches.tsv` | `artifacts/r085-next/assembly/patches.tsv` | 2517182 | `e36cab6dd0aaa0406f7f34263722278b1d4a07f536b766d35493045e55e1bcd5` |
| `artifacts/r085-next/replay/assembly/patches.tsv` | `artifacts/r085-next/assembly/patches.tsv` | 2517182 | `e36cab6dd0aaa0406f7f34263722278b1d4a07f536b766d35493045e55e1bcd5` |
| `artifacts/r085-next/verified/assembly/patches.tsv` | `artifacts/r085-next/assembly/patches.tsv` | 2517182 | `e36cab6dd0aaa0406f7f34263722278b1d4a07f536b766d35493045e55e1bcd5` |
| `artifacts/r085-next/release-check/assembly/patches.tsv` | `artifacts/r085-next/assembly/patches.tsv` | 2517182 | `e36cab6dd0aaa0406f7f34263722278b1d4a07f536b766d35493045e55e1bcd5` |
| `artifacts/r085-v1210-final/source/bore-source.bin` | `artifacts/r085-bores/source/bore-source.bin` | 23345280 | `16e0764d1a0704c8e9b32f942d7bc8aaf23ff5fd0de3dfde3aec1f6516427328` |
| `artifacts/r085-next/replay/source/bore-source.bin` | `artifacts/r085-bores/source/bore-source.bin` | 23345280 | `16e0764d1a0704c8e9b32f942d7bc8aaf23ff5fd0de3dfde3aec1f6516427328` |
| `artifacts/r085-next/verified/source/bore-source.bin` | `artifacts/r085-bores/source/bore-source.bin` | 23345280 | `16e0764d1a0704c8e9b32f942d7bc8aaf23ff5fd0de3dfde3aec1f6516427328` |
| `artifacts/r085-next/release-check/source/bore-source.bin` | `artifacts/r085-bores/source/bore-source.bin` | 23345280 | `16e0764d1a0704c8e9b32f942d7bc8aaf23ff5fd0de3dfde3aec1f6516427328` |
| `artifacts/r085-v1210-final/bores/bores.tsv` | `artifacts/r085-bores/chains/bores.tsv` | 5693716 | `0d41d595ffc50bf8c08f10b95a6c32d8b612df8288c62c8090375a0f9c620755` |
| `artifacts/r085-bores/shoulder-parameters/bores.tsv` | `artifacts/r085-bores/chains/bores.tsv` | 5693716 | `0d41d595ffc50bf8c08f10b95a6c32d8b612df8288c62c8090375a0f9c620755` |
| `artifacts/r085-next/replay/bores/bores.tsv` | `artifacts/r085-bores/chains/bores.tsv` | 5693716 | `0d41d595ffc50bf8c08f10b95a6c32d8b612df8288c62c8090375a0f9c620755` |
| `artifacts/r085-next/verified/bores/bores.tsv` | `artifacts/r085-bores/chains/bores.tsv` | 5693716 | `0d41d595ffc50bf8c08f10b95a6c32d8b612df8288c62c8090375a0f9c620755` |
| `artifacts/r085-next/release-check/bores/bores.tsv` | `artifacts/r085-bores/chains/bores.tsv` | 5693716 | `0d41d595ffc50bf8c08f10b95a6c32d8b612df8288c62c8090375a0f9c620755` |
| `artifacts/r089-integrated/final-worker-body26/report.json` | `artifacts/r089-integrated/worker-body26/report.json` | 4971743 | `090944892e28ceb83c4017ec34bbe5d2aed092b2544cfaefe79fecedf3de8885` |
| `artifacts/neon-core/baseline-replay` | `artifacts/neon-core/baseline` | 1177744 | `abaea1593d740d3c5fbd404179c13f7bda07ee275f12d752c0330611b8f49e10` |
| `artifacts/neon-core/compact-prepare.json` | `artifacts/neon-core/nohash-prepare.json` | 2348920 | `bae90b56348f9115e7045e72fd3673b0d39bd2e4cbb1ecbc264a39be4c8b597f` |
| `artifacts/neon-core/variant-prepare.json` | `artifacts/neon-core/nohash-prepare.json` | 2348920 | `bae90b56348f9115e7045e72fd3673b0d39bd2e4cbb1ecbc264a39be4c8b597f` |
| `artifacts/neon-core/baseline-prepare.json` | `artifacts/neon-core/nohash-prepare.json` | 2348920 | `bae90b56348f9115e7045e72fd3673b0d39bd2e4cbb1ecbc264a39be4c8b597f` |
| `artifacts/neon-core/baseline-replay-prepare.json` | `artifacts/neon-core/nohash-prepare.json` | 2348920 | `bae90b56348f9115e7045e72fd3673b0d39bd2e4cbb1ecbc264a39be4c8b597f` |
| `artifacts/neon-core/normal-separate-prepare.json` | `artifacts/neon-core/nohash-prepare.json` | 2348920 | `bae90b56348f9115e7045e72fd3673b0d39bd2e4cbb1ecbc264a39be4c8b597f` |
| `artifacts/r085-bores/parameters/bores.tsv` | `artifacts/r085-bores/replayed/bores.tsv` | 1517760 | `0053c37e15314283383fc6acd4c85b228003fb80191ebfd62a8f7addb7d76fe4` |

## C — Fichiers suivis

Aucun fichier suivi proposé au retrait. Aucun code ni document historique n’est effacé.

## Conservé

Les deux applications à tester, leurs helpers et ressources, artifacts/release/, la candidate NEON et ses autres paquets de qualification, les deux dépôts Git imbriqués, le formateur Python, les licences, les secrets et la configuration locale. Les modèles CAO, sources utilisateur, rapports, journaux et témoins uniques restent présents. Les 90 binaires sans preuve de reconstruction suffisante ou encore référencés ne sont pas proposés au retrait. Les originaux de B et toutes les sources de A sont exclus de la suppression. La majeure partie du volume restant correspond à ces données uniques de laboratoire, pas à des caches.

## Exécution et vérification après accord

Décision reçue : A+B approuvés et exécutés intégralement, y compris le remplacement des copies par des liens relatifs. La préférence de suppression directe ne remplace pas l’accord sur la liste. Tous les chemins ont passé fabboard clean trash --dry-run, sans refus ni déplacement. Revalider avant exécution, ne contourner aucun refus, et vérifier qu’aucun programme visé n’est en cours d’utilisation. Supprimer directement A par la liste explicite ; pour B, revérifier les deux empreintes, créer un lien relatif temporaire dans le même dossier puis remplacer atomiquement la copie par le lien. Ne suivre aucun lien vers un emplacement hors du projet. Ne toucher ni à la Corbeille existante, ni aux permissions macOS.

Vérifier toutes les empreintes des données B après dédoublonnage, l’existence des sources A, l’absence des binaires A, les empreintes des bundles avant/après et les liens de l’ensemble d’artifacts. Consigner chemins, empreintes et gain mesuré pour la reprise. Les tests et la reconstruction complète restent reportés au prochain développement selon la préférence déjà exprimée ; aucun succès de test natif n’est revendiqué par le nettoyage. Aucun merge ni push implicite.

## Bilan de l’exécution — 21 novembre 2026

Les 320 chemins ont de nouveau passé fabboard clean trash --dry-run, sans refus ni déplacement. Aucun binaire A n’était chargé comme programme par un processus lors du contrôle lsof. Tous les chemins ont été contrôlés : fichiers non suivis, à l’intérieur du projet, sans parent symbolique ni dépôt ou bundle protégé. Les 214 empreintes A et les deux empreintes de chaque couple B ont été revérifiées avant toute modification. Les modes des copies et des originaux B étaient identiques.

A : 214 compilations supprimées directement avec unlink ; leurs sources restent présentes et leurs empreintes sont inchangées. B : 106 copies remplacées par des liens symboliques relatifs, par création d’un lien temporaire puis remplacement atomique avec os.replace. Les 38 originaux restent des fichiers réguliers. Toutes les copies restent accessibles par leurs chemins, avec le SHA-256 prévu. Aucun lien cassé avant ni après l’opération. Aucun fichier suivi supprimé.

Les arbres des deux applications et du dossier de la candidate NEON sont identiques avant/après. Empreintes d’inventaire (chemins, contenu des fichiers, cibles des liens) :

- artifacts/FabSTEP.app : 65b8c190fec519db6dd72080a90838bf18d6f235cc39e6a591c1017c7f3969f3 (4 fichiers réguliers).
- artifacts/release/1.0.0/FabSTEP.app : 16c342f4737a61b367681dac92256dcfb042fd79018193841db66b3126496bf4 (496 fichiers réguliers).
- artifacts/audit-neon/candidate : 65816d979768ede3a75b7459a7e16e5e9e5e36d2d381870c297d5b04b6402893 (511 fichiers réguliers).

Mesures `du -sk artifacts` : 7 384 588 288 octets avant, 5 878 935 552 après, soit 1 505 652 736 octets retirés (1,40 Gio). artifacts passe de 6,9 à 5,5 Gio. Le scan FabBoard du projet passe de 7 536 439 296 à 6 030 786 560 octets, soit 7,0 à 5,6 Gio avant écriture du bilan.

`cargo fmt --all -- --check`, `git diff --check` et `fabboard roadmap lint` ont réussi. Aucun test de géométrie, Clippy, contrôle UI ni build natif supplémentaire n’est revendiqué ; le report choisi est conservé. Les vérifications de cette opération portent sur les empreintes, les sources, les bundles et les liens. Pour rejouer une expérience, produire les sorties dans un nouveau dossier : une écriture à travers un alias B modifierait l’original partagé. Les preuves uniques et les binaires sans preuve de reconstruction restent conservés. La Corbeille existante et les permissions macOS sont intactes. Aucun merge ni push.

## Réponse

L’utilisateur valide explicitement A+B par « oui je valide », y compris les liens relatifs. Les 214 compilations ont été supprimées directement et les 106 copies remplacées par des liens vers 38 originaux conservés.
