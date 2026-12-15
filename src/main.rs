mod cgroup;
mod constants;

use axum::{
    Json, Router,
    extract::State,
    http::{StatusCode, header},
    response::Html,
    routing::get,
};
use serde::Serialize;
use std::sync::Arc;
use tokio::net::TcpListener;

// ヘルスチェックの応答データ。SerializeはJSONに変換するための処理を自動生成する。
// &'static strは、プログラムの実行中ずっと有効な文字列への参照を表す。
#[derive(Serialize)]
struct Health {
    status: &'static str,
}

// 監視値を取得できない場合に、理由をJSONで返す。
#[derive(Serialize)]
struct MetricsErrorResponse {
    error: String,
}

/// HTTPメソッド・URLのパスと、呼び出す関数の対応を登録したRouterを返す。
/// 引数でcgroup読み取り状態を受け取り、本番のサーバーとテストの両方から利用する。
/// get(health)は「GETでアクセスされたらhealth関数を呼ぶ」という登録であり、
/// この関数の中でhealthを実行するわけではない。
fn app(metrics: Arc<cgroup::CgroupMetrics>) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/index.html", get(index))
        .route("/style.css", get(stylesheet))
        .route("/app.js", get(javascript))
        .route("/api/health", get(health))
        .route("/api/metrics", get(metrics_handler))
        .with_state(metrics)
}

/// GET /と/index.htmlへ監視画面を返す。引数はなく、HtmlがHTML用ヘッダーを設定する。
/// &'static strは埋め込み資産を借用し、リクエストごとの文字列コピーを不要にする。
async fn index() -> Html<&'static str> {
    Html(constants::INDEX_HTML)
}

/// GET /style.cssへCSSを返す。タプルでContent-Typeヘッダーと本文を組み合わせる。
/// 引数はなく、戻り値の配列には1個のヘッダー（名前と値の組）を格納する。
async fn stylesheet() -> ([(header::HeaderName, &'static str); 1], &'static str) {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        constants::STYLE_CSS,
    )
}

/// GET /app.jsへJavaScriptを返す。引数はなく、スクリプト用のContent-Typeを明示する。
async fn javascript() -> ([(header::HeaderName, &'static str); 1], &'static str) {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        constants::APP_JS,
    )
}

/// GET /api/healthを受け付け、サーバーが応答できることを示すデータを返す。
/// async fnは非同期関数を定義する構文で、ここではAxumのハンドラーとして使う。
/// 引数は不要。戻り値の`Json<Health>`をAxumがJSON本文とHTTP応答に変換する。
async fn health() -> Json<Health> {
    // 最後の式にセミコロンを付けないことで、その値が関数の戻り値になる。
    Json(Health { status: "ok" })
}

/// GET /api/metricsでcgroup v2から取得したCPU・メモリ使用率を返す。
/// cgroupが読めない場合やCPUの初回測定中は503とエラー理由を返す。
async fn metrics_handler(
    State(metrics): State<Arc<cgroup::CgroupMetrics>>,
) -> Result<Json<cgroup::Metrics>, (StatusCode, Json<MetricsErrorResponse>)> {
    metrics.read().map(Json).map_err(|error| {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(MetricsErrorResponse {
                error: error.to_string(),
            }),
        )
    })
}

/// アプリの起動時に実行され、ポート8080でHTTPリクエストを待ち受ける。
/// #[tokio::main]は、非同期処理を動かす実行環境を準備するマクロ。
/// 引数は不要。`std::io::Result<()>`は、成功時に値を持たず、失敗時にI/Oエラーを返す型。
#[tokio::main]
async fn main() -> std::io::Result<()> {
    // Dockerのポート公開でもアクセスできるよう、全IPv4インターフェースで待ち受ける。
    // .awaitは非同期処理の完了を待つ。末尾の?は失敗した場合にmainからエラーを返す。
    let listener = TcpListener::bind(constants::SERVER_ADDRESS).await?;
    println!("Monitoring dashboard listening on http://localhost:8080");
    // app()のルーティングに従ってリクエストを処理し、サーバーの実行結果を返す。
    axum::serve(listener, app(Arc::new(cgroup::CgroupMetrics::default()))).await
}

// このモジュールはcargo testでのビルド時だけ有効になり、通常の実行には含まれない。
#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpStream;
    use std::{
        fs,
        path::{Path, PathBuf},
        time::{Duration, SystemTime, UNIX_EPOCH},
    };

    /// テスト用サーバーへHTTPリクエストを1回送り、ステータス行・ヘッダー・本文を返す。
    /// methodは"GET"などのメソッド、pathは"/api/health"などのパスを指定する。
    /// &strは文字列を借りて参照する型で、Stringはこの関数が生成して返す文字列の型。
    /// サーバーは通信完了後に停止する。unwrap()は失敗時にテストを失敗させるために使う。
    async fn request(method: &str, path: &str) -> String {
        request_with_app(
            app(Arc::new(cgroup::CgroupMetrics::default())),
            method,
            path,
        )
        .await
    }

    /// 指定したRouterへHTTPリクエストを1回送り、応答全体を文字列で返す。
    async fn request_with_app(app: Router, method: &str, path: &str) -> String {
        // ポート0を指定するとOSが空きポートを割り当て、他のテストやアプリと競合しない。
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        // spawnでサーバーを別の非同期タスクとして動かす。
        // moveは、listenerの所有権をこのタスクへ移し、タスク内で使えるようにする。
        let server = tokio::spawn(async move { axum::serve(listener, app).await });
        let request = format!(
            "{method} {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nContent-Length: 0\r\n\r\n"
        );

        // 標準ライブラリの同期通信は待機中にスレッドを止めるため、専用のスレッドで行う。
        // 同じ非同期実行スレッドで通信を待つと、サーバー側の処理が進まなくなる恐れがある。
        let response = tokio::task::spawn_blocking(move || {
            let timeout = Duration::from_secs(5);
            let mut stream = TcpStream::connect_timeout(&address, timeout).unwrap();
            stream.set_read_timeout(Some(timeout)).unwrap();
            stream.set_write_timeout(Some(timeout)).unwrap();
            stream.write_all(request.as_bytes()).unwrap();
            let mut response = String::new();
            stream.read_to_string(&mut response).unwrap();
            response
        })
        .await;

        // 常時待ち受けるテスト用サーバーを中止し、終了を待ってから応答を返す。
        // let _は、中止に伴うタスクの終了結果を意図的に使わないことを表す。
        server.abort();
        let _ = server.await;
        response.unwrap()
    }

    /// 受信したHTTP応答が「200 OK・JSON形式・指定した本文」であることを検証する。
    /// responseはHTTP応答全体、expected_bodyは期待するJSON文字列を、参照として受け取る。
    /// 戻り値はなく、条件を満たさなければassert!またはassert_eq!でテストを失敗させる。
    fn assert_json_response(response: &str, expected_body: &str) {
        // HTTPでは空行（\r\n\r\n）がヘッダーと本文の区切りになる。
        let (headers, body) = response.split_once("\r\n\r\n").unwrap();
        assert!(headers.starts_with("HTTP/1.1 200 OK\r\n"), "{headers}");
        assert!(
            headers
                .lines()
                .any(|line| line.eq_ignore_ascii_case("content-type: application/json")),
            "{headers}"
        );
        assert_eq!(body, expected_body);
    }

    /// ヘルスチェックがHTTP 200と{"status":"ok"}のJSONを返すことを検証する。
    /// #[tokio::test]は非同期テスト用の実行環境を準備する。引数・戻り値は不要。
    #[tokio::test]
    async fn health_returns_ok_json() {
        // r#"..."#は、JSON中の引用符をエスケープせずに書ける文字列の記法。
        assert_json_response(&request("GET", "/api/health").await, r#"{"status":"ok"}"#);
    }

    /// cgroup v2の試験用ファイルからCPU・メモリ実測値をJSONで返すことを検証する。
    #[tokio::test]
    async fn metrics_returns_measured_percentages_after_cpu_warmup() {
        let root = test_cgroup_root();
        write_test_cgroup(&root, "512\n", "1024\n", "usage_usec 100000\n");
        let app = app(Arc::new(cgroup::CgroupMetrics::new(&root)));

        // 初回はCPUの累積値と時刻を保存するだけなので、測定中の503を返す。
        let warming = request_with_app(app.clone(), "GET", "/api/metrics").await;
        assert!(warming.starts_with("HTTP/1.1 503 Service Unavailable\r\n"));

        std::thread::sleep(Duration::from_millis(10));
        fs::write(root.join("cpu.stat"), "usage_usec 105000\n").unwrap();
        let response = request_with_app(app, "GET", "/api/metrics").await;
        let (headers, body) = response.split_once("\r\n\r\n").unwrap();
        assert!(headers.starts_with("HTTP/1.1 200 OK\r\n"), "{headers}");
        assert!(body.starts_with(r#"{"cpu_percent":"#), "{body}");
        assert!(body.ends_with(",\"memory_percent\":50.0}"), "{body}");
        let cpu_percent = body
            .trim_start_matches(r#"{"cpu_percent":"#)
            .split_once(',')
            .unwrap()
            .0
            .parse::<f64>()
            .unwrap();
        assert!(cpu_percent > 0.0);
        fs::remove_dir_all(root).unwrap();
    }

    /// memory.maxが無制限なら、誤解を招く割合を作らず503と理由を返す。
    #[tokio::test]
    async fn metrics_returns_service_unavailable_when_memory_limit_is_unlimited() {
        let root = test_cgroup_root();
        write_test_cgroup(&root, "512\n", "max\n", "usage_usec 100000\n");
        let app = app(Arc::new(cgroup::CgroupMetrics::new(&root)));
        let response = request_with_app(app, "GET", "/api/metrics").await;
        assert!(response.starts_with("HTTP/1.1 503 Service Unavailable\r\n"));
        assert!(response.contains("memory.maxが無制限"));
        fs::remove_dir_all(root).unwrap();
    }

    /// 各テスト専用の一時ディレクトリを返し、実際のcgroupファイルを変更しない。
    fn test_cgroup_root() -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("team-b-cgroup-{}-{unique}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        root
    }

    /// 試験用のcgroup v2ファイルを作る。
    fn write_test_cgroup(root: &Path, memory_current: &str, memory_max: &str, cpu_stat: &str) {
        fs::write(root.join("cgroup.controllers"), "cpu memory\n").unwrap();
        fs::write(root.join("memory.current"), memory_current).unwrap();
        fs::write(root.join("memory.max"), memory_max).unwrap();
        fs::write(root.join("cpu.stat"), cpu_stat).unwrap();
    }

    /// 未登録のURLへGETすると404 Not Foundになることを検証する。
    /// 引数・戻り値は不要。成功用のAPIに誤って振り分けられないことも確認する。
    #[tokio::test]
    async fn unknown_path_returns_not_found() {
        let response = request("GET", "/api/unknown").await;
        assert!(
            response.starts_with("HTTP/1.1 404 Not Found\r\n"),
            "{response}"
        );
    }

    /// 画面・静的資産・両APIへPOSTすると405 Method Not Allowedになることを検証する。
    /// 引数・戻り値は不要。forで公開パスを順に確認し、読み取り専用の配信を守る。
    #[tokio::test]
    async fn post_is_not_allowed_on_read_only_endpoints() {
        for path in [
            "/api/health",
            "/api/metrics",
            "/",
            "/index.html",
            "/style.css",
            "/app.js",
        ] {
            let response = request("POST", path).await;
            assert!(
                response.starts_with("HTTP/1.1 405 Method Not Allowed\r\n"),
                "{response}"
            );
        }
    }

    /// 画面と参照資産が200で配信され、ブラウザで解釈できるContent-Typeを持つことを確認。
    /// 引数・戻り値は不要。本文の特徴も確認し、誤って別の資産を返す不具合を検出する。
    #[tokio::test]
    async fn dashboard_assets_are_served() {
        for (path, content_type, marker) in [
            ("/", "text/html; charset=utf-8", "<html lang=\"ja\">"),
            (
                "/index.html",
                "text/html; charset=utf-8",
                "<script src=\"/app.js\" defer></script>",
            ),
            ("/style.css", "text/css; charset=utf-8", ".dashboard"),
            ("/app.js", "text/javascript; charset=utf-8", "/api/metrics"),
        ] {
            let response = request("GET", path).await;
            let (headers, body) = response.split_once("\r\n\r\n").unwrap();
            assert!(headers.starts_with("HTTP/1.1 200 OK\r\n"), "{headers}");
            assert!(headers.lines().any(|line| line.eq_ignore_ascii_case(&format!("content-type: {content_type}"))), "{headers}");
            assert!(body.contains(marker), "{path}の本文が想定と異なります");
        }
    }

    /// 未定義の資産やパストラバーサルでHTMLやプロジェクトファイルを返さないことを確認。
    /// 明示した公開パス以外は404とし、APIの404も従来どおり維持する。
    #[tokio::test]
    async fn unknown_assets_are_not_exposed() {
        for path in ["/missing.css", "/Cargo.toml", "/../Cargo.toml"] {
            let response = request("GET", path).await;
            assert!(
                response.starts_with("HTTP/1.1 404 Not Found\r\n"),
                "{response}"
            );
        }
    }
}
