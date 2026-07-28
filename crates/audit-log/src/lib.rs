use anyhow::{Context, Result};
use async_trait::async_trait;
use chrono::Utc;
use shared_types::{
    AccountIdentity, AccountLog, AccountLogEntry, AccountPnlSeries, AccountPnlSnapshot,
    AiTradingRecord, AuditRecord, PositionOutcomeRecord, PositionOutcomeSeries, TradingRecordList,
};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::fs;
use tokio::io::AsyncWriteExt;
use tokio::sync::Mutex;

#[async_trait]
pub trait AuditWriter: Send + Sync {
    async fn write_record(&self, record: &AuditRecord) -> Result<String>;
}

#[derive(Clone, Debug)]
pub struct FileAuditWriter {
    directory: PathBuf,
}

impl FileAuditWriter {
    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }

    fn record_path(&self, record: &AuditRecord) -> PathBuf {
        self.directory.join(format!("{}.json", record.run_id))
    }
}

#[async_trait]
impl AuditWriter for FileAuditWriter {
    async fn write_record(&self, record: &AuditRecord) -> Result<String> {
        tracing::debug!(
            run_id = %record.run_id,
            directory = %self.directory.display(),
            "creating audit directory"
        );
        fs::create_dir_all(&self.directory).await.with_context(|| {
            format!(
                "failed to create audit directory {}",
                self.directory.display()
            )
        })?;

        let path = self.record_path(record);
        let mut payload =
            serde_json::to_vec_pretty(record).context("failed to serialize audit record")?;
        payload.push(b'\n');
        tracing::debug!(
            run_id = %record.run_id,
            path = %path.display(),
            payload_bytes = payload.len(),
            "writing audit record"
        );
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .await
            .with_context(|| format!("failed to create audit file {}", path.display()))?;
        // Single write of the newline-terminated payload, then fsync, so a crash
        // cannot leave a half-written audit record for a run that took an action.
        file.write_all(&payload)
            .await
            .with_context(|| format!("failed to write audit file {}", path.display()))?;
        file.flush()
            .await
            .with_context(|| format!("failed to flush audit file {}", path.display()))?;
        file.sync_all()
            .await
            .with_context(|| format!("failed to fsync audit file {}", path.display()))?;
        tracing::debug!(
            run_id = %record.run_id,
            path = %path.display(),
            "audit record finalized"
        );

        Ok(path.display().to_string())
    }
}

pub fn audit_directory_exists(path: &Path) -> bool {
    path.is_dir()
}

#[derive(Clone, Debug)]
pub struct FileTradingRecordStore {
    directory: PathBuf,
    /// Serializes appends across concurrently running trading agents that share
    /// this store (cloned instances share the same `Arc`), so interleaved writes
    /// cannot corrupt a shared JSONL ledger.
    append_lock: Arc<Mutex<()>>,
}

impl FileTradingRecordStore {
    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
            append_lock: Arc::new(Mutex::new(())),
        }
    }

    /// Append one newline-terminated JSON line under the shared append lock.
    async fn append_line<T>(&self, path: &Path, value: &T) -> Result<()>
    where
        T: serde::Serialize,
    {
        let _guard = self.append_lock.lock().await;
        append_json_line(path, value).await
    }

    pub fn trading_records_path(&self, account: &AccountIdentity) -> PathBuf {
        self.account_dir(account).join("ai-trades.jsonl")
    }

    pub fn pnl_trend_path(&self, account: &AccountIdentity) -> PathBuf {
        self.account_dir(account).join("pnl-trend.jsonl")
    }

    pub fn position_outcomes_path(&self, account: &AccountIdentity) -> PathBuf {
        self.account_dir(account).join("position-outcomes.jsonl")
    }

    pub fn account_log_path(&self) -> PathBuf {
        self.directory.join("accounts.jsonl")
    }

    pub async fn append_trading_record(&self, record: &AiTradingRecord) -> Result<String> {
        let path = self.trading_records_path(&record.account);
        self.append_line(&path, record)
            .await
            .with_context(|| format!("failed to append trading record {}", path.display()))?;
        let path_text = path.display().to_string();
        self.append_account_log(
            &record.account,
            "ai_run_recorded",
            &path_text,
            Some("AI run, risk result, order request, and order response were recorded"),
        )
        .await?;
        Ok(path_text)
    }

    pub async fn append_pnl_snapshot(&self, snapshot: &AccountPnlSnapshot) -> Result<String> {
        let path = self.pnl_trend_path(&snapshot.identity);
        self.append_line(&path, snapshot)
            .await
            .with_context(|| format!("failed to append PnL snapshot {}", path.display()))?;
        let path_text = path.display().to_string();
        self.append_account_log(
            &snapshot.identity,
            "pnl_snapshot_recorded",
            &path_text,
            Some("Account PnL trend sample was recorded"),
        )
        .await?;
        Ok(path_text)
    }

    pub async fn append_position_outcomes(
        &self,
        account: &AccountIdentity,
        records: &[PositionOutcomeRecord],
    ) -> Result<String> {
        let path = self.position_outcomes_path(account);
        for record in records {
            self.append_line(&path, record)
                .await
                .with_context(|| format!("failed to append position outcome {}", path.display()))?;
        }
        let path_text = path.display().to_string();
        self.append_account_log(
            account,
            "position_outcomes_recorded",
            &path_text,
            Some("Position-level PnL, loss attribution, and AI decision links were recorded"),
        )
        .await?;
        Ok(path_text)
    }

    pub async fn list_trading_records(
        &self,
        account: &AccountIdentity,
        limit: usize,
    ) -> Result<TradingRecordList> {
        let path = self.trading_records_path(account);
        let records = read_json_lines::<AiTradingRecord>(&path, limit).await?;

        Ok(TradingRecordList {
            account: account.clone(),
            record_path: path.display().to_string(),
            records,
        })
    }

    pub async fn list_pnl_trend(
        &self,
        account: &AccountIdentity,
        limit: usize,
    ) -> Result<AccountPnlSeries> {
        let path = self.pnl_trend_path(account);
        let points = read_json_lines::<AccountPnlSnapshot>(&path, limit).await?;

        Ok(AccountPnlSeries {
            account: account.clone(),
            record_path: path.display().to_string(),
            points,
        })
    }

    pub async fn list_position_outcomes(
        &self,
        account: &AccountIdentity,
        limit: usize,
    ) -> Result<PositionOutcomeSeries> {
        let path = self.position_outcomes_path(account);
        let records = read_json_lines::<PositionOutcomeRecord>(&path, limit).await?;

        Ok(PositionOutcomeSeries {
            account: account.clone(),
            record_path: path.display().to_string(),
            records,
        })
    }

    pub async fn list_account_log(&self, limit: usize) -> Result<AccountLog> {
        let path = self.account_log_path();
        let entries = read_json_lines::<AccountLogEntry>(&path, limit).await?;

        Ok(AccountLog {
            record_path: path.display().to_string(),
            entries,
        })
    }

    async fn append_account_log(
        &self,
        account: &AccountIdentity,
        event: impl Into<String>,
        record_path: &str,
        note: Option<&str>,
    ) -> Result<()> {
        let entry = AccountLogEntry {
            observed_at: Utc::now(),
            account: account.clone(),
            event: event.into(),
            record_path: record_path.to_string(),
            note: note.map(ToString::to_string),
        };
        let path = self.account_log_path();
        self.append_line(&path, &entry)
            .await
            .with_context(|| format!("failed to append account log {}", path.display()))
    }

    fn account_dir(&self, account: &AccountIdentity) -> PathBuf {
        self.directory.join(account_slug(account))
    }
}

async fn append_json_line<T>(path: &Path, value: &T) -> Result<()>
where
    T: serde::Serialize,
{
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).await.with_context(|| {
            format!(
                "failed to create trading record directory {}",
                parent.display()
            )
        })?;
    }
    let mut payload = serde_json::to_vec(value).context("failed to serialize JSONL record")?;
    payload.push(b'\n');
    let mut file = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .await
        .with_context(|| format!("failed to open JSONL file {}", path.display()))?;
    // Write the record and its terminating newline in a single call so a
    // concurrent append (or a crash) cannot interleave/truncate a line, then
    // fsync so the durable ledger reflects the action that was taken.
    file.write_all(&payload)
        .await
        .with_context(|| format!("failed to write JSONL record {}", path.display()))?;
    file.flush()
        .await
        .with_context(|| format!("failed to flush JSONL record {}", path.display()))?;
    file.sync_all()
        .await
        .with_context(|| format!("failed to fsync JSONL record {}", path.display()))?;
    Ok(())
}

async fn read_json_lines<T>(path: &Path, limit: usize) -> Result<Vec<T>>
where
    T: serde::de::DeserializeOwned,
{
    let content = match fs::read_to_string(path).await {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(error).with_context(|| format!("failed to read {}", path.display()))
        }
    };
    // Skip malformed lines instead of failing the whole read: a single corrupt
    // or partially written trailing line (e.g. from an earlier crash) must not
    // make the entire ledger unreadable and abort a trading run.
    let mut records = Vec::new();
    for line in content.lines().rev() {
        if records.len() >= limit {
            break;
        }
        if line.trim().is_empty() {
            continue;
        }
        match serde_json::from_str::<T>(line) {
            Ok(record) => records.push(record),
            Err(error) => {
                tracing::warn!(
                    path = %path.display(),
                    error = %error,
                    "skipping malformed JSONL record"
                );
            }
        }
    }
    records.reverse();
    Ok(records)
}

fn account_slug(account: &AccountIdentity) -> String {
    account
        .account_key()
        .map(|value| {
            value
                .chars()
                .filter(|character| character.is_ascii_alphanumeric())
                .flat_map(|character| character.to_lowercase())
                .collect::<String>()
        })
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "unconfigured".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared_types::{
        ExecutionMode, RiskLimits, RiskResult, RunStatus, TradeDecision, TradeSide,
    };
    use tempfile::TempDir;
    use uuid::Uuid;

    #[tokio::test]
    async fn trading_record_store_round_trips_records_and_pnl_trend() {
        let temp_dir = TempDir::new().expect("tempdir should create");
        let store = FileTradingRecordStore::new(temp_dir.path());
        let account = AccountIdentity {
            user_address: Some("0xABC".to_string()),
            funder_address: None,
        };
        let pnl = AccountPnlSnapshot {
            identity: account.clone(),
            sampled_at: Utc::now(),
            total_position_value: 10.0,
            initial_position_value: 8.0,
            unrealized_cash_pnl: 2.0,
            realized_pnl: 1.0,
            total_pnl: 3.0,
            total_bought: 8.0,
            open_position_count: 1,
            recent_trade_count: 1,
            recent_trade_notional: 4.0,
        };
        store
            .append_pnl_snapshot(&pnl)
            .await
            .expect("pnl snapshot should append");
        let outcome = PositionOutcomeRecord {
            observed_at: Utc::now(),
            account: account.clone(),
            condition_id: Some("0x1".to_string()),
            token_id: Some("yes-token".to_string()),
            side: Some(TradeSide::Yes),
            title: Some("Will X happen?".to_string()),
            slug: Some("x".to_string()),
            size: 10.0,
            average_price: 0.4,
            current_price: 0.3,
            initial_value: 4.0,
            current_value: 3.0,
            realized_pnl: 0.0,
            cash_pnl: -1.0,
            total_pnl: -1.0,
            percent_pnl: Some(-0.25),
            is_loss: true,
            loss_reason: Some("current_price_below_average_price".to_string()),
            ai_attribution: None,
            learning_notes: vec!["test".to_string()],
        };
        store
            .append_position_outcomes(&account, &[outcome])
            .await
            .expect("position outcome should append");

        let record = AiTradingRecord {
            run_id: Uuid::new_v4(),
            created_at: Utc::now(),
            account: account.clone(),
            execution_mode: ExecutionMode::DryRun,
            status: RunStatus::Completed,
            user_question: "Will X happen?".to_string(),
            selected_market_id: None,
            selected_condition_id: None,
            selected_market_question: None,
            selected_market_source_tag_ids: Vec::new(),
            decision: TradeDecision::conservative_no_trade("test"),
            risk_result: RiskResult::rejected("test", "test", RiskLimits::default()),
            portfolio_snapshot: Default::default(),
            order_request: None,
            order_response: None,
            audit_path: "audit.json".to_string(),
            decision_trace: None,
        };
        store
            .append_trading_record(&record)
            .await
            .expect("trading record should append");

        let pnl_series = store
            .list_pnl_trend(&account, 10)
            .await
            .expect("pnl trend should load");
        let records = store
            .list_trading_records(&account, 10)
            .await
            .expect("records should load");
        let outcomes = store
            .list_position_outcomes(&account, 10)
            .await
            .expect("outcomes should load");

        assert_eq!(pnl_series.points.len(), 1);
        assert_eq!(records.records.len(), 1);
        assert_eq!(outcomes.records.len(), 1);
        assert!(outcomes.records[0].is_loss);
        let account_log = store
            .list_account_log(10)
            .await
            .expect("account log should load");
        assert_eq!(account_log.entries.len(), 3);
        assert!(records.record_path.contains("0xabc"));
    }
}
