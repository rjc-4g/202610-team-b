# サーバー監視ダッシュボード

Rust + Axum + HTML/JavaScript + Docker Composeで開発するサーバー監視ダッシュボードです。
CPU・メモリの値はcgroup v2から読み取る、このアプリを動かしているコンテナ自身の実測値です。ホストPC全体の使用率ではありません。
Docker Composeでビルド・起動できます。Composeで利用する場合、ホストへのRust・Node.jsのインストールは不要です。

## 構成

ブラウザは5秒ごとにAxumの監視APIを呼び出し、Axumはこのアプリ自身のコンテナにあるcgroup v2ファイルからCPU・メモリ使用率を計算します。`/api/health`はサーバーの応答確認用です。

```mermaid
flowchart LR
  Browser[ブラウザ] -->|5秒ごと GET /api/metrics| Axum[Rust Axum]
  Browser -->|手動でGET /api/health| Axum
  Axum -->|読み取り| Cgroup[監視アプリ自身のコンテナのcgroup v2]
  Compose[Docker Compose] --> Axum
```

## 開発環境

- Rust / Cargo（ホストで直接実行・テストする場合。[rustup公式サイト](https://rust-lang.org/tools/install/)からrustupを導入し、`rust-toolchain.toml`に記録された固定版を使用）
- Git
- Docker / Docker Compose v2以降（Composeで起動する場合。WindowsではDocker DesktopをLinuxコンテナモードで起動）

RustはEdition 2024を使用します。ホストで直接ビルドする場合、Windowsの標準構成（MSVC版）では、Rustのインストール時に案内されるVisual Studio C++ Build Toolsも必要です。
インストール後にターミナルを開き直し、利用する方式に応じたコマンドを確認してください（Composeだけを利用する場合、`rustc`・`cargo`の確認は不要です）。

```sh
rustc --version
cargo --version
git --version
docker --version
docker compose version
docker info
```

`docker info`で接続エラーが出る場合はDocker DesktopなどのDockerエンジンを起動してください。
ホスト側にRust環境がある場合、APIの実行・テストにDockerは不要です。

## 起動・テスト

初めて取得する場合は、リポジトリをcloneします。取得済みの場合はそのフォルダに移動してください。

```sh
git clone https://github.com/rjc-4g/202610-team-b.git
cd 202610-team-b
```

### Docker Composeで起動・停止

Dockerエンジンを起動し、`compose.yaml`があるプロジェクトのルートで実行します。

```sh
docker compose up --build
```

初回は固定済みRust環境・依存の取得とリリースビルドに時間がかかります。起動ログが出たら、ブラウザで`http://localhost:8080`を開きます。画面とAPIをホストの`127.0.0.1:8080`だけに公開します。

Composeには`memory.max`を有限にするため`512MiB`のメモリ上限を設定しています。これは学習・動作確認用の余裕を持った仮設定で、計測に基づく本番向け推奨値ではありません。用途に合わせて変更してください。CPUは1コアを100%とする基準のため、複数コアを使うと100%を超える場合があります。

CPUは累積値の差分から計算します。アプリ起動後、最初の`/api/metrics`呼び出しは比較用の基準値を記録するためHTTP 503を返し、次の呼び出しから値を返します。この基準値はアプリ全体で共有するため、別のブラウザやAPIクライアントが先に呼び出すと、画面を開いた時点ですでに値が表示される場合があります。cgroup v2が使えない、必要なファイルを読めない、または`memory.max`が`max`（無制限）の場合も、計算できない理由とHTTP 503を返します。

バックグラウンドで起動する場合は、代わりに以下を実行します。

```sh
docker compose up --build -d
docker compose ps
docker compose logs --tail=50 monitor
```

停止してComposeのコンテナ・ネットワークを削除するには、同じフォルダで実行します。前面起動中は`Ctrl+C`で停止してから実行できます。ビルドしたイメージは残るため再利用できます。

```sh
docker compose down
```

画面・Rustコードを変更した後も`docker compose up --build`で再ビルドしてください。静的ファイルは実行ファイルに埋め込むため、起動中のコンテナには編集が自動反映されません。

8080番が使用中の場合は先に使用中のアプリを停止してください。以前の検証手順で起動した`monitoring-api`が動いている場合は、`docker stop monitoring-api`で停止してからComposeを起動します。Composeの`down`は、その別コンテナを停止しません。

Dockerfileはビルド用と実行用を分けています。実行用にはアプリと同じビルド環境の共有ライブラリだけを含め、root以外のユーザーで動作します。Rust、Cargo、シェルは実行用には含まれません。ビルドには`src/`と`static/`が必要ですが、起動時のソースマウントは不要です。

### Rustをホストで直接実行

```sh
cargo run --locked
```

起動後、ブラウザで`http://localhost:8080`を開くと監視画面を利用できます。停止するには実行中のターミナルで`Ctrl+C`を押します。
コンテナ内からのポート公開にも対応するため、アプリは`0.0.0.0:8080`（全IPv4インターフェース）で待ち受けます。
ポート8080が使用中の場合は、使用しているプロセスを確認し、必要に応じて停止してから起動してください。

この方法ではプロセスが見えるcgroup v2を使います。macOSやWindowsのホストで直接起動した場合、コンテナのcgroup v2を読めないため、画面のメトリクス取得はHTTP 503になります。コンテナの実測値を確認する場合はDocker Composeを使ってください。

画面はCPU・メモリ使用率、接続状態、最終更新日時を表示し、5秒ごとに更新します。CPU使用率は1 CPUコアを100%とするため、複数コアを使用中は100%を超えることがあります。進捗バーは100%で止めますが、数値表示には実測値を表示します。

通信失敗・4秒のタイムアウト・不正なAPI応答ではエラーを表示します。取得済みの値と日時は前回のものとして残し、5秒ごとに再接続します。初回から失敗した場合は値を「—」、日時を「未取得」と表示します。

画面はJavaScriptが有効なブラウザで利用してください。HTML・CSS・JavaScriptはビルド時に実行ファイルへ埋め込むため、`static/`を変更した後は`cargo run --locked`などで再ビルド・再起動し、ブラウザを再読み込みします。実行時の作業フォルダに`static/`を置く必要はありません。

APIは別のターミナルで動作確認できます。PowerShellでは`curl`のエイリアスと区別するため`curl.exe`を使用してください。

```sh
curl --fail-with-body -i http://localhost:8080/api/health
curl --fail-with-body -i http://localhost:8080/api/metrics
```

| メソッド・パス | 応答 |
| --- | --- |
| `GET /api/health` | HTTP 200、`{"status":"ok"}` |
| `GET /api/metrics` | cgroup v2から取得できた場合はHTTP 200、`{"cpu_percent":125.0,"memory_percent":38.2}`のようなJSON |

`/api/metrics`はcgroup v2を読めない、CPU初回測定中、`memory.max`が無制限など、実測値を計算できない場合はHTTP 503と`{"error":"..."}`を返します。画面とAPIの未定義パスは404、公開パスへのPOSTは405を返します。

テストと静的解析は次のコマンドで実行します。

```sh
cargo test --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
```

`cargo test`はcgroup値の解析・計算・例外、メトリクスAPI、ヘルスチェック、画面と静的資産の配信、404・405応答を検証します。HTTPテストはOSが自動割り当てするポートを使用するため、起動済みアプリとも併用できます。

Node.jsが導入済みの場合は、画面処理の単体テストも実行できます（追加パッケージ不要、Node.js v24.6.0で検証）。Node.jsはアプリの起動には不要です。

```sh
node --check static/app.js
node --test tests/dashboard.test.cjs
```

初回取得・5秒間隔の更新、通信失敗と復帰、HTTPエラー、不正な応答、タイムアウトと重複通信防止、CPUが100%を超える場合を検証します。DOM・通信・タイマーを代替した単体テストのため、レイアウトはブラウザで別途確認します。

画面の手動確認は、サーバー起動後に以下を実施してください。

1. `http://localhost:8080`でコンテナ実測値、接続済み、コンテナ監視の説明を確認する。
2. まだ他のクライアントがAPIを呼んでいない場合、測定中の503表示から次の取得で実測値に切り替わることを確認する。他のクライアントが先に呼んでいれば、最初から値が表示されます。
3. ページを開いたままサーバーを停止し、接続エラーと前回値である旨の表示を確認する。
4. サーバーを再起動し、再読み込みなしで接続済みに戻ることを確認する。
5. ブラウザ幅を狭め、カードが縦に並び、横にはみ出さないことを確認する。

ビルド生成物の`target/`は`.gitignore`で除外しています。
アプリケーションの依存バージョンを共有するため、`Cargo.lock`はGitで管理します。

<a id="dockerでの動作確認powershell"></a>

### 補足：Rust開発用コンテナでの実行・テスト（PowerShell）

この節はIssue #2・#3から使用している開発・検証用の手順です。上のComposeはビルド済みアプリを起動し、この手順はRust公式コンテナ内でCargoを実行します。通常の画面確認にはComposeを使用できます。

ホスト側にRustをインストールせずCargoで実行・テストする場合は、Dockerエンジンを起動し、プロジェクトのルートフォルダ（Cargo.tomlがあるフォルダ）に移動して、PowerShellで以下を実行してください。Composeと同じ8080番を使うため、同時起動はできません。

```powershell
docker run --rm --name monitoring-api --publish 127.0.0.1:8080:8080 --memory 512m --mount "type=bind,source=$($PWD.Path),target=/app,readonly" --workdir /app --env CARGO_TARGET_DIR=/tmp/target rust@sha256:7e9eb23ac694dda816c76933ab63b2703e6becbf3b10da90970124656788d47b cargo run --locked
```

ブラウザで`http://localhost:8080`を開くと画面を確認でき、別のターミナルから上記の`curl.exe`でAPIも確認できます。終了するには別のターミナルで`docker stop monitoring-api`を実行します。

テスト・フォーマット確認・静的解析は以下で実行します。

```powershell
docker run --rm --mount "type=bind,source=$($PWD.Path),target=/app,readonly" --workdir /app --env CARGO_TARGET_DIR=/tmp/target rust@sha256:7e9eb23ac694dda816c76933ab63b2703e6becbf3b10da90970124656788d47b sh -c 'cargo test --locked && cargo fmt --all -- --check && cargo clippy --locked --all-targets -- -D warnings'
```

Rust公式イメージは`latest`から取得して確認したdigestで固定しています。
イメージの初回取得、`rust-toolchain.toml`で指定した未導入コンポーネント、Cargo依存ライブラリの取得にはネットワーク接続が必要です。
ソースは読み取り専用でマウントし、ビルド生成物はコンテナ内の一時フォルダに出力します。
コンテナ終了時にコンテナとそのビルド生成物・依存キャッシュは削除されるため、再実行時には依存ライブラリを再取得します。

## フォルダ構成

```text
.
├── .github/
│   └── workflows/  # GitHub ActionsのCI設定
├── docs/           # 設計・作業手順・レビュー・成果発表のドキュメント
├── src/
│   ├── cgroup.rs   # cgroup v2の読み取りと使用率計算
│   ├── constants.rs # 待ち受け設定と埋め込み配信資産
│   └── main.rs     # 画面・監視APIのエントリーポイントとHTTPテスト
├── static/         # HTML・CSS・JavaScript（ビルド時に埋め込み）
├── tests/          # JavaScriptの画面処理テスト
├── .gitignore
├── .dockerignore   # Dockerに送るビルド対象の制限
├── Dockerfile      # Rustビルドと最小実行環境のマルチステージ構成
├── compose.yaml    # ローカル起動・停止とポート公開
├── Cargo.toml      # Rustプロジェクトの定義
├── Cargo.lock      # 依存バージョンの固定
├── rust-toolchain.toml # Rust / Cargoのバージョン固定
└── README.md
```

未実装の空フォルダには、Gitで管理するために`.gitkeep`を配置しています。実ファイルを追加したら削除できます。

## ドキュメント

詳細は[ドキュメント一覧](docs/README.md)を参照してください。

## Author
[株式会社ＲＪＣ](https://www.r-jc.jp/) システム開発部第4グループ
