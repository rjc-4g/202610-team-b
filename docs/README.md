# ドキュメント

プロジェクトのドキュメントをこのフォルダに格納します。
必要になった時点でMarkdownファイルを追加してください。

## 記載方針

- ルートのREADMEには、プロジェクト概要、現在の利用方法、起動・停止・テストの基本手順を記載します。
- 開発ルールは[開発ルール](development-rules.md)と[ライブラリ利用ルール](dependencies.md)で管理し、ルートのREADMEには本文を記載しません。
- Issueごとの実装経緯、判断理由、遭遇した問題と対応、検証結果、未完了事項は`docs/issues/`に記載します。
- 作業記録は`issue-<番号>-<概要>.md`という名前で作成し、対象Issueと記録日を明記します。実施済み・未確認・未実施を区別し、後から確認した結果は日付を添えて追記します。

## プロジェクトの検討記録

[project-inception/README.md](project-inception/README.md)に、企画・実装方針・Issue計画・GitHub運用・セットアップ手順をまとめています。

## 作業記録

| ドキュメント | 内容 |
| --- | --- |
| [Issue #2：Rust開発環境とリポジトリの初期化](issues/issue-2-setup.md) | 初期化の実装経緯、環境の問題と対応、検証結果、レビュー事項 |
| [Issue #3：Axumによるダミー監視API](issues/issue-3-monitoring-api.md) | API実装、承認済み依存の導入と固定、HTTPテスト、検証結果、レビュー事項 |
| [Issue #4：サーバー監視ダッシュボード](issues/issue-4-dashboard.md) | 監視画面、静的資産の埋め込み配信、自動更新・エラー復帰、検証結果、レビュー事項 |
| [Issue #5：DockerfileとCompose](issues/issue-5-docker.md) | マルチステージビルド、ポート公開、起動・停止手順、検証結果、レビュー事項 |
| [Issue #6：GitHub Actionsで自動テストとDockerビルド](issues/issue-6-ci.md) | CIの起動条件、Rust検証、Dockerビルド、CI失敗と修正の学習記録 |
| [Issue #7：cgroup v2でCPU・メモリ実測値を取得](issues/issue-7-cgroup.md) | cgroup v2の読み取り、使用率計算、Composeのメモリ上限、検証結果 |
| [Issue #8：AIコードレビュー・README・成果発表](issues/issue-8-review-demo.md) | AIレビューの人間確認、README、デモ手順、学習の振り返り |

## その他のドキュメント

開発手順、コミット・push、コメント、定数の管理方針は[開発ルール](development-rules.md)を参照してください。

ライブラリ・ツールチェーンの導入と固定方法は[ライブラリ利用ルール](dependencies.md)を参照してください。

## 今後追加するドキュメントの例

| ファイル名の例 | 内容 |
| --- | --- |
| architecture.md | システム構成・設計方針 |
| development.md | 開発環境の準備・作業手順 |
| api.md | API仕様 |
| review.md | AIレビュー結果・人間による検証・対応方針 |
| demo.md | デモ手順・学習成果・改善点 |

起動・停止の基本手順はルートの[README.md](../README.md)に記載し、詳細な補足をこのフォルダにまとめます。

## Pull Requestレビュー記録

[reviews/README.md](reviews/README.md)にPRごとのレビュー結果、確認手順、学習記録をまとめます。
