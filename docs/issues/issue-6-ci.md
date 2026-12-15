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

GitHub Actionsの実行には、このブランチをpushし、`main`向けPull Requestを作成する必要がある。開発ルールに従い、pushとPull Request作成はユーザーから明示的な依頼があるまで行わない。

Issueの完了条件にある「CIの失敗と修正の履歴」は、GitHub上で実際の失敗・修正後の成功を確認してから記録する。失敗を意図的に起こす場合は、その時点で対象PRと失敗させる内容を明示し、修正コミットで正常化する。現時点ではGitHub Actionsの実行、意図的な失敗、修正後の再実行は未実施である。

## 未完了事項

- push後、PRでfmt・Clippy・test・Docker buildの結果を確認する。
- CIの失敗を安全に体験し、その原因、修正、再実行結果を記録する。
- PR作成・レビュー・マージは別途行う。

### 実行記録

- 2026-12-15：ローカルのRust検証とDockerイメージビルドは成功した。GitHub Actions上のworkflow実行結果はまだない。
