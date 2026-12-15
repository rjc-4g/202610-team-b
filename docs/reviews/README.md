# Pull Requestレビュー記録

PRごとに`pr-<PR番号>.md`を作成し、レビューの結果と確認手順を残します。Issueの実装記録とは分けて管理します。

| PR | 関連Issue | レビュー記録 |
| --- | --- | --- |
| [#9：Rust開発環境とGitリポジトリの構築](https://github.com/rjc-4g/202610-team-b/pull/9) | [#2](https://github.com/rjc-4g/202610-team-b/issues/2) | [PR #9のレビューと学習記録](pr-9.md) |
| [#10：Axumでダミー監視APIを実装](https://github.com/rjc-4g/202610-team-b/pull/10) | [#3](https://github.com/rjc-4g/202610-team-b/issues/3) | [PR #10のレビュー記録](pr-10.md) |
| [#12：サーバー監視ダッシュボードを実装](https://github.com/rjc-4g/202610-team-b/pull/12) | [#4](https://github.com/rjc-4g/202610-team-b/issues/4) | [PR #12のレビュー記録](pr-12.md) |
| [#13：DockerfileとComposeで起動可能にする](https://github.com/rjc-4g/202610-team-b/pull/13) | [#5](https://github.com/rjc-4g/202610-team-b/issues/5) | [PR #13のレビュー記録](pr-13.md) |
| [#14：GitHub Actionsで自動テストとDockerビルド](https://github.com/rjc-4g/202610-team-b/pull/14) | [#6](https://github.com/rjc-4g/202610-team-b/issues/6) | [PR #14のレビュー記録](pr-14.md) |
| [#15：cgroup v2からコンテナ実測値を取得](https://github.com/rjc-4g/202610-team-b/pull/15) | [#7](https://github.com/rjc-4g/202610-team-b/issues/7) | [PR #15のレビュー記録](pr-15.md) |
| [#16：AIレビューと成果デモを記録](https://github.com/rjc-4g/202610-team-b/pull/16) | [#8](https://github.com/rjc-4g/202610-team-b/issues/8) | [PR #16のレビュー記録](pr-16.md) |

## 記録する内容

1. 対象PR・Issue・レビュー日時・対象コミットSHA・比較先のSHA。
2. 結論と指摘。修正が必須の事項、任意の提案、未検証の事項を区別する。
3. 指摘の根拠となるファイル・行・再現手順・期待する修正。
4. 実施した確認コマンドと結果。作者の報告、自分の実行結果、CI結果を分ける。
5. 何を学ぶために、何を確認し、その結果をどう判断したか。
6. 人間のレビュー担当者が確認することと、その判断。
7. GitHubへのコメント投稿・承認・マージ・文書の公開状況。

再レビューでは以前の結果を消さず、対象SHAと日付を付けた節を追加します。記録内の状態は確認時点のものとし、現在の進捗はGitHubを確認してください。

レビュー記録を作成しただけで、GitHub上のApprove、Issueの完了、ProjectのDoneへの移動が実施されたことにはなりません。
