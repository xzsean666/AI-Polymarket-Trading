use search_client::{SearchApiClient, SearchProvider};
use std::time::Duration;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let client = SearchApiClient::new("http://ssr:10010", Duration::from_secs(60), 6, true)?;

    for query in [
        "Will Argentina win the 2026 FIFA World Cup?",
        "Will the U.S. invade Iran before 2027?",
    ] {
        println!("=== {query} ===");
        let response = client.search(query, &[], None).await?;
        println!(
            "total_results={} results={}",
            response.total_results,
            response.results.len()
        );
        for result in &response.results {
            println!(
                "- source={} published_at={:?} title={:?}",
                result.source,
                result.published_at,
                &result.title.chars().take(70).collect::<String>()
            );
            println!(
                "  content={:?}",
                &result.content.chars().take(120).collect::<String>()
            );
            println!(
                "  full_content_len={:?}",
                result
                    .full_content
                    .as_ref()
                    .map(|text| text.chars().count())
            );
        }
        println!();
    }

    Ok(())
}
