# Bundled runtimes

Nothing is downloaded at build or run time. AMD FidelityFX (`fsr/`) and SDL3 are committed with their licenses. The Microsoft Direct3D 12 Agility SDK and the NVIDIA DLSS and Streamline DLLs are **not committed**, because their proprietary licenses do not fit a GPL-3.0 repository. Take them from the official Microsoft and NVIDIA releases, put them at the paths below and check the SHA-256. The hashes match the versions pinned by upstream VODKA.

| Component | Version | Files | SHA-256 |
| --- | --- | --- | --- |
| Microsoft Direct3D 12 Agility SDK | 1.620.2 | `D3D12/D3D12Core.dll` | `70A6D47D335B4A15180544C01A35B84474522A369DC582D85FE057313A3AEAA0` |
| NVIDIA DLSS (upscaling) | 310.9.16 | `dlss/nvngx_dlss.dll` | `D00B5B0AB29C3CA101B70C3A5ECB3A01B7EF33766A3383A28A18623083E6123E` |
| NVIDIA DLSS Ray Reconstruction | 310.9.16 | `dlss/nvngx_dlssd.dll` | `B49435AE346F227FEAFE7BBE937D88277EA0EE7323975EC06488F377FDB46CEE` |
| NVIDIA Streamline | 2.14.16 | `streamline/sl.interposer.dll` | `B1D7395AEBD7B9722841D64DCF7433680020B6A8E421F851C16D5BA0C2182EDF` |
| NVIDIA DLSS Frame Generation model | Streamline 2.14.16 | `streamline/nvngx_dlssg.dll` | `8D59D49B36410DD6B62FEF2503A5871D347415BD85D943FA0848563A95DD50C7` |
| AMD FidelityFX loader | SDK 2.4.0 | `fsr/amd_fidelityfx_loader_dx12.dll` | `E2191D3C0828BE45EB8AFFD4E3EC0378F2293ADC345B772A7170EDCF3B021ECB` |
| AMD FidelityFX upscaler | SDK 2.4.0 | `fsr/amd_fidelityfx_upscaler_dx12.dll` | `AAD4FCCCCB29084A655F9A4F9F613BD22C8C03FB4A0F8840148CC6543B4CCACE` |
| AMD FidelityFX frame generation | SDK 2.4.0 | `fsr/amd_fidelityfx_framegeneration_dx12.dll` | `E6843252F58B0341A0D80F6A20BC0D840643EE95BC48C22CAC08745344577BB6` |
| SDL3 | 3.4.20 | `SDL3.dll` | `66844F10251CC1C10619ED5D8E4E3224F564900EE6D69BA87D63DE782ADDAE40` |

License files kept in these folders:

- `D3D12/LICENSE.txt`, `D3D12/LICENSE-CODE.txt`
- `dlss/LICENSE.txt`
- `streamline/license.txt`, `streamline/3rd-party-licenses.md`, `streamline/nvngx_dlss.license.txt`, `streamline/reflex.license.txt`
- `fsr/LICENSE.md`
- `sdl3-license.txt`

Other files in `streamline/` (sl.common, sl.dlss_g, sl.reflex, sl.pcl) belong to the same Streamline 2.14.16 package.
