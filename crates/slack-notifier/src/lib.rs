use std::time::Duration;

/// Minimal Slack Incoming Webhook client. Knows nothing about trading domain
/// types — callers pass fully-formatted message text.
///
/// A Slack outage or misconfiguration must never affect trading, so `send`
/// never returns an error: failures are logged at `warn` and swallowed.
#[derive(Clone)]
pub struct SlackNotifier {
    client: reqwest::Client,
    webhook_url: Option<String>,
}

impl SlackNotifier {
    /// `webhook_url = None` disables all notifications; `send` becomes a no-op.
    pub fn new(webhook_url: Option<String>) -> Self {
        let client = reqwest::Client::builder()
            // Slack's API is external and unrelated to the Polymarket-only SS
            // proxy tunnel, so bypass it (same reasoning as llm-core).
            .no_proxy()
            .timeout(Duration::from_secs(10))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self {
            client,
            webhook_url,
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.webhook_url.is_some()
    }

    pub async fn send(&self, text: impl Into<String>) {
        let Some(url) = self.webhook_url.as_ref() else {
            tracing::debug!("slack notifications disabled; skipping send");
            return;
        };
        let text = text.into();
        let body = serde_json::json!({ "text": text });
        match self.client.post(url).json(&body).send().await {
            Ok(response) if !response.status().is_success() => {
                let status = response.status();
                let body_text = response.text().await.unwrap_or_default();
                tracing::warn!(
                    status = %status,
                    body = %body_text,
                    "slack webhook returned a non-success status"
                );
            }
            Ok(_) => {}
            Err(error) => {
                tracing::warn!(error = %error, "failed to send slack notification");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[test]
    fn disabled_when_no_webhook_url_configured() {
        assert!(!SlackNotifier::new(None).is_enabled());
    }

    #[test]
    fn enabled_when_webhook_url_configured() {
        assert!(SlackNotifier::new(Some("https://hooks.slack.com/services/x".to_string())).is_enabled());
    }

    #[tokio::test]
    async fn send_is_a_noop_without_a_webhook_url() {
        // No mock server registered; if this tried to make a request it would
        // fail/panic since there's no listener to hit.
        SlackNotifier::new(None).send("should never be sent").await;
    }

    #[tokio::test]
    async fn send_posts_text_payload_to_configured_webhook() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/webhook"))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&server)
            .await;

        let notifier = SlackNotifier::new(Some(format!("{}/webhook", server.uri())));
        notifier.send("hello from tests").await;
    }

    #[tokio::test]
    async fn send_logs_and_swallows_non_success_status() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/webhook"))
            .respond_with(ResponseTemplate::new(500))
            .expect(1)
            .mount(&server)
            .await;

        let notifier = SlackNotifier::new(Some(format!("{}/webhook", server.uri())));
        // Must not panic or propagate an error.
        notifier.send("this will fail").await;
    }
}
