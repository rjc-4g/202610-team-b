//! cgroup v2からコンテナ自身のCPU・メモリ使用率を読み取る。

use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
    time::Instant,
};

use serde::Serialize;

/// 監視APIが返す、コンテナのCPU・メモリ使用率。
#[derive(Debug, Serialize)]
pub struct Metrics {
    pub cpu_percent: f64,
    pub memory_percent: f64,
}

/// cgroup情報の取得や数値計算に失敗した理由。
#[derive(Debug, PartialEq)]
pub enum MetricsError {
    CgroupV2Unavailable,
    FileReadFailed(&'static str),
    InvalidValue(&'static str),
    MemoryLimitUnlimited,
    CpuSampleWarmingUp,
    CpuCounterReset,
    StatePoisoned,
}

impl std::fmt::Display for MetricsError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            Self::CgroupV2Unavailable => "cgroup v2を利用できません",
            Self::FileReadFailed(file) => match *file {
                "cgroup.controllers" => "cgroup v2のコントローラー情報を読み取れません",
                "memory.current" => "memory.currentを読み取れません",
                "memory.max" => "memory.maxを読み取れません",
                "cpu.stat" => "cpu.statを読み取れません",
                _ => "cgroup v2の情報を読み取れません",
            },
            Self::InvalidValue(file) => match *file {
                "memory.current" => "memory.currentの値が不正です",
                "memory.max" => "memory.maxの値が不正です",
                "cpu.stat" => "cpu.statのusage_usecが不正です",
                _ => "cgroup v2の値が不正です",
            },
            Self::MemoryLimitUnlimited => "memory.maxが無制限のためメモリ使用率を計算できません",
            Self::CpuSampleWarmingUp => "CPU使用率を計算するための初回測定中です",
            Self::CpuCounterReset => "CPU累積値がリセットされたため再測定中です",
            Self::StatePoisoned => "CPU測定状態を利用できません",
        };
        formatter.write_str(message)
    }
}

/// CPU累積値を比較するため、前回の使用量と取得時刻を保存する。
#[derive(Clone, Copy)]
struct CpuSample {
    usage_usec: u64,
    captured_at: Instant,
}

/// cgroup v2のファイルを読み、前回との差からCPU使用率を計算する。
pub struct CgroupMetrics {
    root: PathBuf,
    previous_cpu_sample: Mutex<Option<CpuSample>>,
}

impl Default for CgroupMetrics {
    fn default() -> Self {
        Self::new(crate::constants::CGROUP_V2_ROOT)
    }
}

impl CgroupMetrics {
    /// cgroupファイルのルートを受け取り、CPU測定状態を初期化する。
    /// ルートを引数にすることで、一時ファイルを使った単体テストもできる。
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            previous_cpu_sample: Mutex::new(None),
        }
    }

    /// cgroup v2のファイルを読み、両方の使用率を返す。
    /// 初回の呼び出しはCPU累積値の基準を記録し、次回まで「測定中」を返す。
    pub fn read(&self) -> Result<Metrics, MetricsError> {
        fs::read_to_string(self.root.join("cgroup.controllers"))
            .map_err(|_| MetricsError::CgroupV2Unavailable)?;

        let memory_current =
            parse_memory_current(&read_cgroup_file(&self.root, "memory.current")?)?;
        let memory_limit = parse_memory_max(&read_cgroup_file(&self.root, "memory.max")?)?;
        let memory_percent = calculate_memory_percent(memory_current, memory_limit)?;

        let usage_usec = parse_cpu_usage_usec(&read_cgroup_file(&self.root, "cpu.stat")?)?;
        let current_sample = CpuSample {
            usage_usec,
            captured_at: Instant::now(),
        };
        let mut previous_cpu_sample = self
            .previous_cpu_sample
            .lock()
            .map_err(|_| MetricsError::StatePoisoned)?;
        // 取得順と計算順が並行リクエストで入れ替わらないよう、前回値の更新と計算を続けて行う。
        let previous_sample = previous_cpu_sample.replace(current_sample);
        let cpu_percent = calculate_cpu_percent(previous_sample, current_sample)?;

        Ok(Metrics {
            cpu_percent,
            memory_percent,
        })
    }
}

/// cgroup v2ファイルを読み、読み取り失敗をAPIで扱えるエラーに変換する。
fn read_cgroup_file(root: &Path, name: &'static str) -> Result<String, MetricsError> {
    fs::read_to_string(root.join(name)).map_err(|_| MetricsError::FileReadFailed(name))
}

/// memory.currentのバイト数を整数として読む。
fn parse_memory_current(contents: &str) -> Result<u64, MetricsError> {
    contents
        .trim()
        .parse()
        .map_err(|_| MetricsError::InvalidValue("memory.current"))
}

/// memory.maxを読む。`max`は上限なしを表し、Noneで返す。
fn parse_memory_max(contents: &str) -> Result<Option<u64>, MetricsError> {
    let value = contents.trim();
    if value == "max" {
        return Ok(None);
    }
    value
        .parse()
        .map(Some)
        .map_err(|_| MetricsError::InvalidValue("memory.max"))
}

/// memory.current ÷ memory.max × 100でメモリ使用率を計算する。
fn calculate_memory_percent(
    memory_current: u64,
    memory_limit: Option<u64>,
) -> Result<f64, MetricsError> {
    let Some(memory_limit) = memory_limit else {
        return Err(MetricsError::MemoryLimitUnlimited);
    };
    if memory_limit == 0 {
        return Err(MetricsError::InvalidValue("memory.max"));
    }
    Ok((memory_current as f64 / memory_limit as f64 * 100.0).min(100.0))
}

/// cpu.statから累積CPU使用時間usage_usecを探して読む。
fn parse_cpu_usage_usec(contents: &str) -> Result<u64, MetricsError> {
    contents
        .lines()
        .find_map(|line| {
            let mut fields = line.split_whitespace();
            (fields.next()? == "usage_usec").then(|| fields.next())
        })
        .flatten()
        .and_then(|value| value.parse().ok())
        .ok_or(MetricsError::InvalidValue("cpu.stat"))
}

/// `Δusage_usec ÷ Δ経過時間_usec × 100`でCPU使用率を求める。
/// 1 CPUコアを使い切った状態を100%とするため、複数コアでは100%を超える。
fn calculate_cpu_percent(
    previous: Option<CpuSample>,
    current: CpuSample,
) -> Result<f64, MetricsError> {
    let Some(previous) = previous else {
        return Err(MetricsError::CpuSampleWarmingUp);
    };
    if current.usage_usec < previous.usage_usec {
        return Err(MetricsError::CpuCounterReset);
    }
    let elapsed_usec = current
        .captured_at
        .saturating_duration_since(previous.captured_at)
        .as_micros();
    if elapsed_usec == 0 {
        return Err(MetricsError::CpuSampleWarmingUp);
    }
    Ok((current.usage_usec - previous.usage_usec) as f64 / elapsed_usec as f64 * 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn memory_max_supports_number_and_unlimited_marker() {
        assert_eq!(parse_memory_max("1048576\n").unwrap(), Some(1_048_576));
        assert_eq!(parse_memory_max("max\n").unwrap(), None);
        assert_eq!(
            parse_memory_max("unknown"),
            Err(MetricsError::InvalidValue("memory.max"))
        );
    }

    #[test]
    fn memory_percent_uses_current_over_limit() {
        assert_eq!(calculate_memory_percent(25, Some(100)).unwrap(), 25.0);
        assert_eq!(
            calculate_memory_percent(1, None),
            Err(MetricsError::MemoryLimitUnlimited)
        );
        assert_eq!(
            calculate_memory_percent(1, Some(0)),
            Err(MetricsError::InvalidValue("memory.max"))
        );
    }

    #[test]
    fn cpu_stat_finds_usage_usec_without_assuming_line_order() {
        assert_eq!(
            parse_cpu_usage_usec("user_usec 20\nusage_usec 12345\nsystem_usec 5\n").unwrap(),
            12_345
        );
        assert_eq!(
            parse_cpu_usage_usec("user_usec 20\n"),
            Err(MetricsError::InvalidValue("cpu.stat"))
        );
    }

    #[test]
    fn cpu_percent_uses_one_core_as_one_hundred_percent() {
        let start = Instant::now();
        let previous = CpuSample {
            usage_usec: 10_000,
            captured_at: start,
        };
        let one_core = CpuSample {
            usage_usec: 110_000,
            captured_at: start + Duration::from_millis(100),
        };
        let two_cores = CpuSample {
            usage_usec: 210_000,
            captured_at: start + Duration::from_millis(100),
        };

        assert_eq!(
            calculate_cpu_percent(Some(previous), one_core).unwrap(),
            100.0
        );
        assert_eq!(
            calculate_cpu_percent(Some(previous), two_cores).unwrap(),
            200.0
        );
    }

    #[test]
    fn cpu_percent_requires_valid_elapsed_and_monotonic_samples() {
        let now = Instant::now();
        let sample = CpuSample {
            usage_usec: 100,
            captured_at: now,
        };
        assert_eq!(
            calculate_cpu_percent(None, sample),
            Err(MetricsError::CpuSampleWarmingUp)
        );
        assert_eq!(
            calculate_cpu_percent(Some(sample), sample),
            Err(MetricsError::CpuSampleWarmingUp)
        );

        let reset = CpuSample {
            usage_usec: 50,
            captured_at: now + Duration::from_millis(1),
        };
        assert_eq!(
            calculate_cpu_percent(Some(sample), reset),
            Err(MetricsError::CpuCounterReset)
        );
    }

    #[test]
    fn cgroup_file_read_failure_is_reported() {
        let missing_root = Path::new("/path/that/does/not/exist");
        assert_eq!(
            read_cgroup_file(missing_root, "memory.current"),
            Err(MetricsError::FileReadFailed("memory.current"))
        );
    }
}
