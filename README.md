<p align="center"><img src="assets/branding/raincheck-logo.png" width="108" alt="Raincheck water drop"></p>

# Raincheck Viewer 0.9.15

Raincheck is an independent Second Life and OpenSim viewer maintained by KShirai99.

## Graphics

- Set **Maximum nearby lights** up to 256. Ray-traced local shadows have their own smaller budget.
- On GPUs with ray queries, use **Blended alpha shadows** to let light through hair and translucent materials. In indirect lighting, adjust **Sky light kept in closed rooms** to control how much ambient light reaches interiors.
- Adjust **Shadow softness on translucent surfaces** to sharpen shadows on hair, fabric and glass independently of opaque surfaces. Start at 1× to follow the sun and lamp settings, use 0× for hard edges or raise it to 2× for softer shadows.
- For portraits, turn off MSAA, choose exact transparency and enable **Isolate blended alpha depth** under Depth of field. The viewer focuses translucent layers separately from the background. Cutout photos use the standard path.

## Privacy

Raincheck uses its own settings, cache and OS credential entries. Log in again on first launch. Crash diagnostics stay on this computer. The viewer has no public bug submission service, remote news feed or automatic version check. Grid login, in-world services and content still use the network. Abuse reports use the connected grid's reporting system.

## Builds

Install Rust with rustup. Windows builds require Visual Studio C++ tools and the Windows SDK. Linux builds require ALSA, udev, xkbcommon and Wayland development packages.

```sh
cargo build --locked --release -p raincheck-viewer
```

Builds use the graphics dependencies in `vendor/wgpu`. DLSS builds are disabled. The workflow packages unsigned Windows and Linux binaries on main. A matching version tag such as `v0.9.15` publishes the archives and SHA-256 checksums to [Releases](https://github.com/KShirai99/RaincheckViewer/releases). Install updates manually.

## Licensing

Distributed under [GPL-3.0-or-later](LICENSE). See [modifications and original credits](NOTICE.md), [third-party licenses](THIRD-PARTY-LICENSES.md) and [trademark notices](TRADEMARKS.md).
