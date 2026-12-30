<p align="center"><img src="assets/branding/raincheck-logo.png" width="108" alt="Raincheck"></p>

# Raincheck Viewer 0.9.16

Second Life と OpenSim に対応したビューアです。KShirai99 が開発・配布しています。

**この版はプレリリースです。** [ダウンロードと更新履歴](https://github.com/KShirai99/RaincheckViewer/releases/tag/0.9.16)から、お使いの OS に合うファイルを選んでください。

## 0.9.16 で変わったこと

車の窓を背に人物を撮ると、窓の枠を境に、同じ毛束が急にぼけて見えることがありました。髪も窓もピントの位置より奥にあると、遠くの窓に合わせて髪までぼかしていたためです。今回の修正で、手前の髪と遠くのガラスを分けてぼかすようにしました。毛先の周りに黒い縁が出る現象も修正しました。

影の描画も見直しました。

- 髪が肌のすぐ近くにあるときも、頬や額に毛先の影が落ちやすくなりました。
- 髪越しに見える窓には、ガラスの位置で計算した影が映ります。髪の下にある衣服にも、その位置に合った影が落ちます。
- 光の量を十分に測れた箇所では、周囲の画素と平均する処理を省きました。細い毛束の隙間から差す光が残ります。

## 起動と更新

| OS | ダウンロードするファイル | 展開後に起動するファイル |
| --- | --- | --- |
| Windows x64 | `Raincheck-Viewer-v0.9.16-windows-x64.zip` | `raincheck-viewer.exe` |
| Linux x64 | `Raincheck-Viewer-v0.9.16-linux-x64.tar.gz` | `./raincheck-viewer` |

1. 起動中の Raincheck を終了し、ダウンロードしたファイルを新しいフォルダーに展開します。
2. `assets` フォルダーは実行ファイルと同じ場所に置いたまま、上の表のファイルを起動します。
3. 0.9.15 からの更新なら、設定はそのまま使えます。新しい版の動作を確認するまでは、以前のフォルダーを残しておくと安心です。

配布ファイルは未署名です。ダウンロード時の破損を確認するには、同じ名前の末尾に `.sha256` が付いたファイルも保存してください。

**Windows** では、ダウンロード先で PowerShell を開き、次のコマンドで表示されるハッシュ値を `.sha256` ファイルの先頭の値と照合します。英字の大文字と小文字は区別しません。

```powershell
Get-FileHash .\Raincheck-Viewer-v0.9.16-windows-x64.zip -Algorithm SHA256
```

**Linux** では、両方のファイルを置いたディレクトリで次のコマンドを実行します。

```sh
sha256sum -c Raincheck-Viewer-v0.9.16-linux-x64.tar.gz.sha256
```

## 髪にピントを合わせ、背景の窓をぼかす

`Ctrl + P` で「初期設定」を開き、「グラフィック」→「画像」に進みます。

1. 「アンチエイリアシング」は「SMAA」など、MSAA 以外の方式を選びます。
2. 「透明度」の「透明な面の描画順」を「正確」にします。
3. 「被写界深度」と「半透明の深度を分離」をオンにし、顔にピントを合わせます。

窓枠の前で毛先が重なる位置までカメラを少し動かしてみてください。窓枠をまたいでも、毛先だけが急にぼけることなく、髪と背景の距離感が保たれます。この設定はレイトレーシングに対応していない環境でも使えます。切り抜き写真では通常の被写界深度処理に切り替わります。

## 髪が落とす影と、髪に落ちる影

レイトレーシング対応の GPU とドライバーが必要です。「グラフィック」→「ライト」で「影の品質」を「低」以上にしてから、「レイトレーシング」タブで「太陽の影のレイトレーシング」をオンにします。

頬に落ちる**髪の影**を調整するときは、「アルファブレンドの影」をオンにします。毛先や薄い布の透け具合に応じて光が通ります。半透明の面が何枚も重なる場面では描画負荷が上がります。

髪やガラスに**落ちる影の輪郭**は、「半透明面に落ちる影の柔らかさ」で調整します。まずは標準の 1 倍で試してください。輪郭をくっきりさせるには 0 倍に近づけ、柔らかくするには最大 2 倍まで上げます。壁や地面など、不透明な面の設定は変わりません。

太陽の影に変化がない場合は、「太陽の影の柔らかさ」が 0 になっていないか確認してください。元の値が 0 だと、倍率を上げても影は硬いままです。室内の照明にも反映するには「ローカルライトの影」をオンにします。

「近くの最大光源数」は最大 256 個です。このうち、レイトレーシングで影を描く光源の数は別に設定します。

<a id="privacy"></a>
## 設定と通信

Raincheck は設定、キャッシュ、OS に保存するログイン情報を専用の領域で管理します。ほかのビューアから移行した場合は、初回にログインし直してください。

クラッシュ時の診断情報は端末内に保存されます。不具合の自動送信、起動時のバージョン確認、お知らせの外部取得は行いません。更新は[配布ページ](https://github.com/KShirai99/RaincheckViewer/releases)から手動で行ってください。ログインやコンテンツの読み込みには通信が必要です。迷惑行為の通報は接続先グリッドの機能を使います。

## ソースからのビルド

[0.9.16 のソース](https://github.com/KShirai99/RaincheckViewer/tree/0.9.16)と rustup を用意します。Windows では Visual Studio の C++ ビルドツールと Windows SDK、Linux では ALSA、udev、xkbcommon、Wayland の開発用パッケージが必要です。ソースのルートディレクトリで実行してください。

```sh
cargo build --locked --release -p raincheck-viewer
```

描画には同梱の `vendor/wgpu` を使います。配布版に DLSS は含まれません。

## ライセンス

[GPL-3.0-or-later](LICENSE) に基づいて配布しています。[変更点とクレジット](NOTICE.md)、[第三者ライセンス](THIRD-PARTY-LICENSES.md)、[商標について](TRADEMARKS.md)もご確認ください。

Raincheck Viewer は Linden Lab が提供、サポートする製品ではありません。

<details>
<summary>English</summary>

Raincheck is an independentSecond Life and OpenSim viewer maintained by KShirai99.

### Graphics

- Set **Maximum nearby lights** up to 256. Ray-traced local shadows have their own smaller budget.
- On GPUs with ray queries, use **Blended alpha shadows** to let light through hair and translucent materials. In indirect lighting, adjust **Sky light kept in closed rooms** to control how much ambient light reaches interiors.
- Adjust **Shadow softness on translucent surfaces** to sharpen shadows on hair, fabric and glass independently of opaque surfaces. Start at 1× to follow the sun and lamp settings, use 0× for hard edges or raise it to 2× for softer shadows.
- For portraits, turn off MSAA, choose exact transparency and enable **Isolate blended alpha depth** under Depth of field. The viewer focuses translucent layers separately from the background. Cutout photos use the standard path.

### Privacy

Raincheck uses its own settings, cache and OS credential entries. Log in again on first launch. Crash diagnostics stay on this computer. The viewer has no public bug submission service, remote news feed or automatic version check. Grid login, in-world services and content still use the network. Abuse reports use the connected grid's reporting system.

### Builds

Install Rust with rustup. Windows builds require Visual Studio C++ tools and the Windows SDK. Linux builds require ALSA, udev, xkbcommon and Wayland development packages.

```sh
cargo build --locked --release -p raincheck-viewer
```

Builds use the graphics dependencies in `vendor/wgpu`. DLSS builds are disabled. Unsigned Windows and Linux packages and their SHA-256 checksums are available from [Releases](https://github.com/KShirai99/RaincheckViewer/releases). Install updates manually.

### Licensing

Distributed under [GPL-3.0-or-later](LICENSE). See [modifications and original credits](NOTICE.md), [third-party licenses](THIRD-PARTY-LICENSES.md) and [trademark notices](TRADEMARKS.md).

</details>
