# Issue #7：cgroup v2でCPU・メモリ実測値を取得

- 対象：[Issue #7](https://github.com/rjc-4g/202610-team-b/issues/7)
- 記録日：2026-12-15
- 作業ブランチ：`feature/issue7`

## 目的

固定値ではなく、アプリが動作するコンテナ自身のcgroup v2からCPU・メモリ使用率を取得する。cgroupが使えない場合や割合を計算できない場合は、その理由をAPIから返す。

## 実装と判断

- `src/cgroup.rs`を追加し、`memory.current`、`memory.max`、`cpu.stat`を読み取る。
- メモリ使用率は`memory.current ÷ memory.max × 100`で計算する。`memory.max`が`max`なら有限の上限がないため割合を計算せず、APIはHTTP 503と理由を返す。
- CPU使用率は`usage_usec`と単調時計の前回値との差から求める。1 CPUコアを100%とし、複数コア使用時は100%を超える値を許す。初回・カウンターリセット直後は測定中としてHTTP 503を返す。
- Docker Desktopの確認環境ではcgroup v2とCPU・メモリのコントローラーを利用できたが、既定のコンテナは`memory.max=max`だった。このためComposeサービスに512MiBの開発用上限を設定した。
- 512MiBは動作確認で有限の分母を用意するための仮設定であり、計測や本番負荷に基づく推奨値ではない。用途に応じて調整する。
- CPU表示は100%を超える数値を保ち、進捗バーだけを100%で止める。
- ホスト上で直接実行すると、特にmacOS・Windowsではコンテナのcgroupを読めないため、メトリクスAPIが503になり得る。コンテナ実測の確認にはComposeを使う。

## 検証結果

実施したコマンド、結果、環境依存の制約をここに記録する。

| 確認項目 | 結果 |
| --- | --- |
| `cargo run --locked` | 起動を確認。ホストのヘルスチェックは200、cgroup v2がないためメトリクスAPIは503。確認後にCtrl+Cで停止 |
| `cargo fmt --all -- --check` | 成功 |
| `cargo clippy --locked --all-targets -- -D warnings` | 成功 |
| `cargo test --locked` | 13件成功。最初は実行環境のTCP待受制限で失敗したため、権限付きで再実行 |
| `node --check static/app.js` / `node --test tests/dashboard.test.cjs` | 構文確認成功、7件成功 |
| `docker compose config --format json` | 成功。`mem_limit`は536870912 bytes（512MiB） |
| `docker compose up --build -d`と実コンテナAPI | ビルド・起動成功。初回メトリクスAPIは測定中の503、1秒後は200でCPU・メモリ実測JSONを確認。確認後`docker compose down`で停止 |
| `git diff --check` | 成功 |

## 未確認事項

- 512MiBは学習用の設定値であり、異なるアプリ負荷・ホスト構成での適正値は測定していない。
- macOS・Windowsでホスト直接起動した場合の503表示は、画面テストとREADMEの説明で扱う。コンテナcgroupの実測にはLinuxコンテナ環境が必要。

## 実行記録

- 2026-12-15：Docker Desktopのcgroup v2環境で実コンテナを起動し、`memory.max`に512MiBが適用された状態でメトリクスAPIの測定中・成功応答を確認。
- 2026-12-15：macOSホストで直接起動し、ヘルスチェック200、メトリクスAPI503（cgroup v2を利用できない）を確認。
