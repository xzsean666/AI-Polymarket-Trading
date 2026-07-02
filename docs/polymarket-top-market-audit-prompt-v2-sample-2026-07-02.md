# Polymarket Top Market Audit

- Generated at: 2026-07-02 09:09:16.330551110 UTC
- Config: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../configs/production.example.toml`
- LLM: `openai` / `gpt-5.5`
- Search sources: `news, reddit`
- Limit: `1`
- Top market fetch limit: `20`
- Concurrency: `1`
- Per-market timeout seconds: `300`
- Problem markets: `0`

## Summary

| # | Top Market | YES | NO | Match | AI P(YES) | Gap | Action | Conf | Risk | Evidence | Fresh 7d | Best Source | Flags |
|---:|---|---:|---:|---|---:|---:|---|---:|---|---:|---:|---|---|
| 1 | Will USA win the 2026 FIFA World Cup? | 0.0275 | 0.9725 | yes | 0.0320 | 0.0045 | NoTrade | 0.58 | decision_not_executable | 5 | 40 | wire_or_major | low_confidence |

## 1. Will USA win the 2026 FIFA World Cup?

- Top market ID: `558943`
- Condition ID: `0xcdb1f0400949238a63d3e88243d2ada08cd9c2a71985ced9f0cfd5e66354cf90`
- YES/NO price: `0.0275` / `0.9725`
- Duration: `59572 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/40d86ad6-f848-469e-9c1b-87f2c8dec748.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558943`
- Selected condition: `0xcdb1f0400949238a63d3e88243d2ada08cd9c2a71985ced9f0cfd5e66354cf90`
- Selected question: Will USA win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `USA, United States men's national soccer team, USMNT, 2026 FIFA World Cup, FIFA World Cup 2026 winner, World Cup champion 2026`
- Queries:
  - USA win 2026 FIFA World Cup prediction market
  - USMNT 2026 World Cup winner odds
  - 2026 FIFA World Cup outright winner USA
  - Will United States win the 2026 FIFA World Cup market
  - FIFA World Cup 2026 champion prediction market

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| USA win 2026 FIFA World Cup prediction market | 10 | 16 | news:ok(15), reddit:ok(1) |
| USMNT 2026 World Cup winner odds | 10 | 16 | news:ok(15), reddit:ok(1) |
| 2026 FIFA World Cup outright winner USA | 10 | 15 | news:ok(15), reddit:ok(0) |
| Will United States win the 2026 FIFA World Cup market | 10 | 20 | news:ok(15), reddit:ok(5) |

### Evidence Quality
- Results: `40` total, `40` dated, `40` fresh within 7d, `40` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-06-28T09:12:00+00:00` to `2026-07-02T09:02:12+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=1, subject_specialist=1, market_data_or_odds=27, aggregator=11`
- Top publishers: `USA Today=10, FOX Sports=9, Squawka=5, AL.com=4, CBS Sports=3, Yahoo Sports=3, ESPN=1, New York Post=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-07-02T04:38:00Z | United States vs. Belgium 2026 World Cup odds: Americans in a toss-up to make quarterfinals - The New York Times | https://news.google.com/rss/articles/CBMikwFBVV95cUxPQkoyVnFtRzhFRXh5Y19SR1JQbTd0d2ZOM3BDYm9iQjBKbng5eVIzdzFCN3g5UGZrdExIdXhHckY5aUhFR3pHdWRfMThIVThfX2hGNnNzaWV4U2lqQy1BMk1BTHozYklNNS1sSnlDdi1zd05ReXVCaGx3OXpqZjJaamZnMmZvQnlYWWdQckJQNGFVR1E?oc=5 |
| news | ESPN | subject_specialist | 2026-07-01T19:57:00Z | USMNT World Cup bracket scenarios, odds to advance, predicted path to knockouts - ESPN | https://news.google.com/rss/articles/CBMi2wFBVV95cUxPMFJWcEszMl9kNHQ0YVNDOTQ1RFRuRVJvdW9jT21DakVoQ21vWjZkVTc5eUE2Vi11ZHUwNEVwajVwYzVMRDFaWHNfZzNLb3dlQjRGRzFST0VnNk9VYk45RVVjQTdKZVZkRnlIaUJLd1QzbHhTUktkVEluclAwaEk5N3lzV0d5Y0VYYnJGclUwUFpsOXp4Mmg1NTBMbVc1MTJUaF95ZUk4SXY5aGlfNHJzY3lxUFR1SzlMSnRSUE5VdHMtSGhXUEUwZlBKZXRnQldQX0JEcUlsNEdwQ0k?oc=5 |
| news | FOX Sports | market_data_or_odds | 2026-07-02T04:47:06Z | 2026 World Cup Odds: USMNT Generating Record-Breaking Soccer Handle - FOX Sports | https://news.google.com/rss/articles/CBMiqwFBVV95cUxOQU9weDA1MGJCYlZZZmZYYi1SZGNnS3A4a3hNS040MHpRQUpzRkFtRmM2NkFpUkpPT3lJSTFId2NEcGRrMEFycW04RU1JS2VEekVXbXllSERuemp1QnVEanpUT2NSWmRrcHN3eklUNWVPSGhoNFU1YzdDS1NLVmo4RDBTNnk3OVQ4U0dGckFVWnBVQlptQ1JSamlYNmxmaWNhcVdfUzNPbW9HUGPSAasBQVVfeXFMT2pNYmM2Q2c0V1Y0SFhSdERhbFF2Yklud2x6aUM0MjBRemRvQlRHeFJBYnRTYmxLaWVfaHdBWHFUQXJOTWtJRldxXzdQRFh2MkFXV1h0RDRmak81cjVMdk1mc01PT1JPUWk2WC1GaTB1OEdVejlDc0VucHpwZW4xcVdpQnNhSXJNSjFmNDROTFBYVlVCdThNc2VtNTNEZk5uNXppaGtmellFaFB3?oc=5 |
| news | CBS Sports | market_data_or_odds | 2026-07-01T22:06:03Z | USMNT vs. Bosnia and Herzegovina odds, prediction: 2026 World Cup Round of 32 picks by expert on 12-5 run - CBS Sports | https://news.google.com/rss/articles/CBMi4wFBVV95cUxOeWRhNjdySzRQcG5jcWFGUHhneVlDakVLOEJCYVdyODkzVW9PZ0RGTFY4OWU1ZWs3dmgzU2ZEX1lqTkR2UzdNYTBSNl9SRFEwVktiMUpRdmVBYUhKdzdPN2VWQS1NcVVMOVdpVk9fZmpUaXhNM0pGSXpMMnZPT2ZrNmQ2a3BNQ0E2YW10TEhYOExTMmJVbmlfb1BWSG5YcDhXd21tQnFBQ05Ec1E1S3Y0RmhkemprMGNqMGZ2OVJCd0J6M1AzeTcyYkgydmNNVXB0NG5KTzdDSlRhSl9Eck83cEU5NA?oc=5 |
| news | Squawka | market_data_or_odds | 2026-07-02T09:02:12Z | USA to win World Cup 2026 odds: Latest outright odds as Stars and Stripes make Last 16 - Squawka | https://news.google.com/rss/articles/CBMif0FVX3lxTFBCSnFqck5wX0c0S1dacGM5dk1WR3N2NXpGcjNlXy1HUE81bjFlakFrd0RGeEZhaExqZ29uOWVnUTZ1TXQxUlBEWjNnWnpVU2xTaDBualkyQkNmakJDUlBXak96NnRkYjBvQ0d5RlFBWDNxd0djUGxLR1RzeDgwTHc?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0320`
- Confidence: `0.5800`
- Edge: `0.0045`
- Reasoning: USA appears to have reached the knockout stage and has improved its outright odds, but the available evidence mainly says they are around a toss-up or slight favorite in the next match against Belgium, not that they have a strong tournament-winning profile. A 3.2% estimate is only modestly above the 2.75% market price, far below the conservative trade threshold. NO also has no edge because the market already prices USA as very unlikely to win. Preserve capital and avoid trading.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.032,
  "market_probability": 0.0275,
  "edge": 0.0045,
  "confidence": 0.58,
  "reasoning": "USA appears to have reached the knockout stage and has improved its outright odds, but the available evidence mainly says they are around a toss-up or slight favorite in the next match against Belgium, not that they have a strong tournament-winning profile. A 3.2% estimate is only modestly above the 2.75% market price, far below the conservative trade threshold. NO also has no edge because the market already prices USA as very unlikely to win. Preserve capital and avoid trading.",
  "timeline_summary": "Post-event evidence from July 1 indicates USA beat Bosnia and reached the last 16. Newer July 2 evidence is pre-event for USA vs Belgium, describing the match as a toss-up or USA as a slight favorite to make the quarterfinals. There is no decisive post-event evidence that USA advanced beyond Belgium or materially changed their title probability.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Most evidence is odds/betting coverage and aggregators; only limited major/specialist reporting, and no decisive post-event result beyond reaching the last 16.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "United States vs. Belgium 2026 World Cup odds: Americans in a toss-up to make quarterfinals - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMikwFBVV95cUxPQkoyVnFtRzhFRXh5Y19SR1JQbTd0d2ZOM3BDYm9iQjBKbng5eVIzdzFCN3g5UGZrdExIdXhHckY5aUhFR3pHdWRfMThIVThfX2hGNnNzaWV4U2lqQy1BMk1BTHozYklNNS1sSnlDdi1zd05ReXVCaGx3OXpqZjJaamZnMmZvQnlYWWdQckJQNGFVR1E?oc=5",
      "summary": "Major-source evidence says USA is in a toss-up against Belgium to reach the quarterfinals, supporting some but limited title upside."
    },
    {
      "source": "news",
      "title": "USMNT World Cup bracket scenarios, odds to advance, predicted path to knockouts - ESPN",
      "url": "https://news.google.com/rs...
```
