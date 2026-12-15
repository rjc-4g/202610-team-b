# Issue #6：GitHub Actionsで自動テストとDockerビルド

- 対象：[Issue #6](https://github.com/rjc-4g/202610-team-b/issues/6)
- 記録日：2026-12-15
- 作業ブランチ：`feature/issue6`

## 目的

Pull Requestと`main`へのpushをきっかけに、Rustの整形・静的解析・テストとDockerイメージのビルドを自動で確認する。CIが失敗したときに原因を読み、修正して再実行する流れも学ぶ。

## 実装

- `.github/workflows/ci.yml`を追加した。
- `main`を対象にするPull Requestと、`main`へのpushでワークフローを起動する。
- GitHub Actionsの権限は`contents: read`に限定した。
- fmt、Clippy、Rustテスト、Dockerビルドを個別のstepに分け、失敗した工程をログから特定できる構成にした。
- `rust-toolchain.toml`と`Cargo.lock`を使用し、CIだけ別バージョンのRustや依存関係を使わないようにした。
- GHCRへの公開はIssueで任意とされているため含めていない。

## ローカル確認

この作業で実行する確認項目と結果を記録する。

| 確認項目 | 結果 |
| --- | --- |
| `cargo run --locked` | 起動し、`http://localhost:8080`で待受を確認後、停止 |
| `cargo fmt --all -- --check` | 成功 |
| `cargo clippy --locked --all-targets -- -D warnings` | 成功 |
| `cargo test --locked` | 6件成功。最初は実行環境のTCP待受制限で失敗したため、権限制限外で再実行 |
| `docker build --tag server-monitoring-dashboard:ci .` | 成功。Docker Desktopでイメージ作成 |
| `git diff --check` | 成功 |
| ワークフローYAMLの構文確認 | Ruby YAML parserで成功。GitHub Actions固有の検証を行う`actionlint`は環境に未導入 |

## GitHub Actionsでの確認と学習記録

Pull Request [#14](https://github.com/rjc-4g/202610-team-b/pull/14)でGitHub Actionsの実行を確認した。

### 意図的な失敗と修正

CIの流れを確認するため、PRブランチに一時的なステップを追加し、全検証の最後に`exit 1`を実行した。この変更はアプリのコードや通常の検証コマンドを変えず、失敗を起こす場所を明確にした練習用のもの。

| 項目 | 結果 |
| --- | --- |
| 失敗させた工程 | `CI失敗の練習（一時的）`。fmt、Clippy、Rustテスト、Dockerビルドの後に実行 |
| 失敗実行 | [Actions run #49442275304](https://github.com/rjc-4g/202610-team-b/actions/runs/49442275304) |
| 失敗の原因 | 練習用ステップに書いた`exit 1`が終了コード1を返した。ログに`Process completed with exit code 1`と表示された |
| それ以前の検証 | fmt、Clippy、Rustテスト、Dockerビルドはすべて成功。アプリの不具合ではなく、意図した最終ステップだけが失敗 |
| 修正 | コミット[`e70f7fc`](https://github.com/rjc-4g/202610-team-b/commit/e70f7fc211397897a4a1deaacacf4d43295b3d0b)で練習用ステップを削除 |
| 修正後の再実行 | [Actions run #49442903891](https://github.com/rjc-4g/202610-team-b/actions/runs/49442903891)。全ステップ成功 |

### 学んだこと

PRのChecksから失敗した実行を開くと、失敗したstep名、実行コマンド、終了コードを確認できる。今回のログでは、それ以前の検査が成功し、最後に追加した`exit 1`だけが失敗していたため、失敗箇所と原因を切り分けられた。修正コミットをpushすると同じPRでCIが再実行され、全stepが成功してPRのチェックが緑に戻ることを確認した。

## 未完了事項

- PRのレビューとマージは別途行う。

### 実行記録

- 2026-12-15：PR #14のGitHub Actions初回実行（[run #49440962924](https://github.com/rjc-4g/202610-team-b/actions/runs/49440962924)）は成功。fmt、Clippy、Rustテスト、Dockerビルドの全stepが成功した。
- 2026-12-15：作業記録更新後の実行（[run #49441331784](https://github.com/rjc-4g/202610-team-b/actions/runs/49441331784)）も全step成功。
- 2026-12-15：[run #49442275304](https://github.com/rjc-4g/202610-team-b/actions/runs/49442275304)で練習用`exit 1`により意図的に失敗させ、ログを確認。
- 2026-12-15：コミット`e70f7fc`で練習用stepを削除。[run #49442903891](https://github.com/rjc-4g/202610-team-b/actions/runs/49442903891)で修正後の成功を確認。
