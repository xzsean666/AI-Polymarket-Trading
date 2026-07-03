# Polymarket Top Market Audit

- Generated at: 2026-07-03 02:11:01.337414739 UTC
- Config: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../configs/production.example.toml`
- LLM: `openai` / `gpt-5.5`
- Search sources: `news, reddit, truth_social, x`
- Limit: `50`
- Top market fetch limit: `150`
- Concurrency: `2`
- Per-market timeout seconds: `360`
- Problem markets: `0`

## Summary

| # | Top Market | YES | NO | Match | AI P(YES) | Gap | Action | Conf | Risk | Evidence | Fresh 7d | Best Source | Flags |
|---:|---|---:|---:|---|---:|---:|---|---:|---|---:|---:|---|---|
| 1 | Will USA win the 2026 FIFA World Cup? | 0.0265 | 0.9735 | yes | 0.0350 | 0.0085 | NoTrade | 0.60 | decision_not_executable | 8 | 37 | wire_or_major |  |
| 2 | Will Mexico win the 2026 FIFA World Cup? | 0.0360 | 0.9640 | yes | 0.0300 | -0.0060 | NoTrade | 0.62 | decision_not_executable | 8 | 29 | wire_or_major |  |
| 3 | Will Morocco win the 2026 FIFA World Cup? | 0.0235 | 0.9765 | yes | 0.0300 | 0.0065 | NoTrade | 0.55 | decision_not_executable | 8 | 18 | subject_specialist | low_confidence |
| 4 | Will Croatia win the 2026 FIFA World Cup? | 0.0005 | 0.9995 | yes | 0.0000 | -0.0005 | NoTrade | 0.60 | decision_not_executable | 8 | 38 | wire_or_major |  |
| 5 | Will Paraguay win the 2026 FIFA World Cup? | 0.0015 | 0.9985 | yes | 0.0040 | 0.0025 | NoTrade | 0.70 | decision_not_executable | 8 | 37 | wire_or_major |  |
| 6 | Will Egypt win the 2026 FIFA World Cup? | 0.0015 | 0.9985 | yes | 0.0040 | 0.0025 | NoTrade | 0.58 | decision_not_executable | 8 | 36 | official | low_confidence |
| 7 | Will Belgium win the 2026 FIFA World Cup? | 0.0125 | 0.9875 | yes | 0.0150 | 0.0025 | NoTrade | 0.58 | decision_not_executable | 8 | 38 | wire_or_major | low_confidence |
| 8 | Will Cape Verde win the 2026 FIFA World Cup? | 0.0005 | 0.9995 | yes | 0.0005 | 0.0000 | NoTrade | 0.58 | decision_not_executable | 8 | 37 | official | low_confidence |
| 9 | Will Canada win the 2026 FIFA World Cup? | 0.0025 | 0.9975 | yes | 0.0035 | 0.0010 | NoTrade | 0.68 | decision_not_executable | 8 | 28 | wire_or_major |  |
| 10 | Will Portugal win the 2026 FIFA World Cup? | 0.0655 | 0.9345 | yes | 0.0650 | -0.0005 | NoTrade | 0.55 | decision_not_executable | 8 | 29 | market_data_or_odds | low_confidence |
| 11 | Will Norway win the 2026 FIFA World Cup? | 0.0185 | 0.9815 | yes | 0.0180 | -0.0005 | NoTrade | 0.58 | decision_not_executable | 8 | 39 | official | low_confidence |
| 12 | Will Argentina win the 2026 FIFA World Cup? | 0.1955 | 0.8045 | yes | 0.1900 | -0.0055 | NoTrade | 0.58 | decision_not_executable | 8 | 38 | subject_specialist | low_confidence |
| 13 | Will Algeria win the 2026 FIFA World Cup? | 0.0005 | 0.9995 | yes | 0.0020 | 0.0015 | NoTrade | 0.60 | decision_not_executable | 8 | 19 | wire_or_major |  |
| 14 | Will France win the 2026 FIFA World Cup? | 0.3425 | 0.6575 | yes | 0.3100 | -0.0325 | NoTrade | 0.60 | decision_not_executable | 8 | 36 | wire_or_major |  |
| 15 | Will Colombia win the 2026 FIFA World Cup? | 0.0245 | 0.9755 | yes | 0.0300 | 0.0055 | NoTrade | 0.58 | decision_not_executable | 8 | 38 | wire_or_major | low_confidence |
| 16 | Will Ghana win the 2026 FIFA World Cup? | 0.0005 | 0.9995 | yes | 0.0050 | 0.0045 | NoTrade | 0.65 | decision_not_executable | 8 | 28 | wire_or_major |  |
| 17 | Will Australia win the 2026 FIFA World Cup? | 0.0015 | 0.9985 | yes | 0.0015 | 0.0000 | NoTrade | 0.68 | decision_not_executable | 8 | 31 | wire_or_major |  |
| 18 | Will Switzerland win the 2026 FIFA World Cup? | 0.0065 | 0.9935 | yes | 0.0080 | 0.0015 | NoTrade | 0.55 | decision_not_executable | 8 | 38 | official | low_confidence |
| 19 | Will Spain win the 2026 FIFA World Cup? | 0.1265 | 0.8735 | yes | 0.1300 | 0.0035 | NoTrade | 0.55 | decision_not_executable | 8 | 39 | official | low_confidence |
| 20 | Will Brazil win the 2026 FIFA World Cup? | 0.0635 | 0.9365 | yes | 0.0800 | 0.0165 | NoTrade | 0.58 | decision_not_executable | 8 | 37 | wire_or_major | low_confidence |
| 21 | Will England win the 2026 FIFA World Cup? | 0.0765 | 0.9235 | yes | 0.0800 | 0.0035 | NoTrade | 0.55 | decision_not_executable | 8 | 28 | wire_or_major | low_confidence |
| 22 | Will Jesus Christ return before 2027? | 0.0185 | 0.9815 | yes | 0.0010 | -0.0175 | NoTrade | 0.60 | decision_not_executable | 8 | 25 | market_data_or_odds |  |
| 23 | Will Oprah Winfrey win the 2028 Democratic presidential nomination? | 0.0075 | 0.9925 | yes | 0.0030 | -0.0045 | NoTrade | 0.55 | decision_not_executable | 8 | 30 | wire_or_major | low_confidence |
| 24 | Will LeBron James win the 2028 US Presidential Election? | 0.0065 | 0.9935 | yes | 0.0010 | -0.0055 | NoTrade | 0.58 | decision_not_executable | 8 | 28 | wire_or_major | low_confidence |
| 25 | Will Bernie Sanders win the 2028 Democratic presidential nomination? | 0.0075 | 0.9925 | yes | 0.0050 | -0.0025 | NoTrade | 0.55 | decision_not_executable | 8 | 18 | wire_or_major | low_confidence |
| 26 | Will Chelsea Clinton win the 2028 Democratic presidential nomination? | 0.0085 | 0.9915 | yes | 0.0035 | -0.0050 | NoTrade | 0.60 | decision_not_executable | 8 | 22 | wire_or_major |  |
| 27 | Will Andrew Yang win the 2028 Democratic presidential nomination? | 0.0065 | 0.9935 | yes | 0.0030 | -0.0035 | NoTrade | 0.55 | decision_not_executable | 8 | 27 | market_data_or_odds | low_confidence |
| 28 | Will Byron Donalds win the 2028 Republican presidential nomination? | 0.0075 | 0.9925 | yes | 0.0065 | -0.0010 | NoTrade | 0.55 | decision_not_executable | 8 | 24 | wire_or_major | low_confidence |
| 29 | Will Hunter Biden win the 2028 Democratic presidential nomination? | 0.0065 | 0.9935 | yes | 0.0015 | -0.0050 | NoTrade | 0.58 | decision_not_executable | 8 | 14 | wire_or_major | low_confidence |
| 30 | Will Hillary Clinton win the 2028 Democratic presidential nomination? | 0.0075 | 0.9925 | yes | 0.0050 | -0.0025 | NoTrade | 0.58 | decision_not_executable | 8 | 24 | wire_or_major | low_confidence |
| 31 | Will LeBron James win the 2028 Democratic presidential nomination? | 0.0075 | 0.9925 | yes | 0.0020 | -0.0055 | NoTrade | 0.58 | decision_not_executable | 8 | 28 | wire_or_major | low_confidence |
| 32 | Will Tim Walz win the 2028 US Presidential Election? | 0.0065 | 0.9935 | yes | 0.0055 | -0.0010 | NoTrade | 0.55 | decision_not_executable | 8 | 28 | market_data_or_odds | low_confidence |
| 33 | Will George Clooney win the 2028 Democratic presidential nomination? | 0.0065 | 0.9935 | yes | 0.0030 | -0.0035 | NoTrade | 0.55 | decision_not_executable | 8 | 27 | market_data_or_odds | low_confidence |
| 34 | Will Tim Walz win the 2028 Democratic presidential nomination? | 0.0065 | 0.9935 | yes | 0.0150 | 0.0085 | NoTrade | 0.45 | decision_not_executable | 8 | 15 | market_data_or_odds | low_confidence |
| 35 | Will Mike Pence win the 2028 Republican presidential nomination? | 0.0065 | 0.9935 | yes | 0.0030 | -0.0035 | NoTrade | 0.60 | decision_not_executable | 8 | 28 | market_data_or_odds |  |
| 36 | Strait of Hormuz traffic returns to normal by end of June? | 0.0025 | 0.9975 | yes | 0.0200 | 0.0175 | NoTrade | 0.55 | decision_not_executable | 8 | 13 | wire_or_major | low_confidence |
| 37 | Will Beto O’Rourke win the 2028 Democratic presidential nomination? | 0.0065 | 0.9935 | yes | 0.0050 | -0.0015 | NoTrade | 0.55 | decision_not_executable | 8 | 25 | wire_or_major | low_confidence |
| 38 | Will Kim Kardashian win the 2028 Democratic presidential nomination? | 0.0065 | 0.9935 | yes | 0.0010 | -0.0055 | NoTrade | 0.58 | decision_not_executable | 8 | 24 | wire_or_major | low_confidence |
| 39 | Will Phil Murphy win the 2028 Democratic presidential nomination? | 0.0065 | 0.9935 | yes | 0.0050 | -0.0015 | NoTrade | 0.55 | decision_not_executable | 8 | 20 | wire_or_major | low_confidence |
| 40 | Will MrBeast win the 2028 Democratic presidential nomination? | 0.0075 | 0.9925 | yes | 0.0010 | -0.0065 | NoTrade | 0.60 | decision_not_executable | 8 | 33 | market_data_or_odds |  |
| 41 | Will the U.S. invade Iran before 2027? | 0.1350 | 0.8650 | yes | 0.1200 | -0.0150 | NoTrade | 0.56 | decision_not_executable | 8 | 31 | wire_or_major | low_confidence |
| 42 | Will Zohran Mamdani win the 2028 Democratic presidential nomination? | 0.0075 | 0.9925 | yes | 0.0010 | -0.0065 | NoTrade | 0.60 | decision_not_executable | 8 | 12 | wire_or_major |  |
| 43 | Will Liz Cheney win the 2028 Democratic presidential nomination? | 0.0075 | 0.9925 | yes | 0.0020 | -0.0055 | NoTrade | 0.58 | decision_not_executable | 8 | 28 | wire_or_major | low_confidence |
| 44 | Will China invade Taiwan by end of 2026? | 0.0365 | 0.9635 | yes | 0.0400 | 0.0035 | NoTrade | 0.55 | decision_not_executable | 8 | 23 | wire_or_major | low_confidence |
| 45 | Will Kim Kardashian win the 2028 US Presidential Election? | 0.0065 | 0.9935 | yes | 0.0010 | -0.0055 | NoTrade | 0.55 | decision_not_executable | 8 | 28 | market_data_or_odds | low_confidence |
| 46 | Will Roberto Sánchez Palomino win the 2026 Peruvian presidential election? | 0.0005 | 0.9995 | yes | 0.0010 | 0.0005 | NoTrade | 0.86 | decision_not_executable | 8 | 26 | wire_or_major |  |
| 47 | Will Vivek Ramaswamy win the 2028 US Presidential Election? | 0.0065 | 0.9935 | yes | 0.0050 | -0.0015 | NoTrade | 0.55 | decision_not_executable | 8 | 32 | market_data_or_odds | low_confidence |
| 48 | Will John Thune win the 2028 Republican presidential nomination? | 0.0065 | 0.9935 | yes | 0.0030 | -0.0035 | NoTrade | 0.56 | decision_not_executable | 8 | 29 | market_data_or_odds | low_confidence |
| 49 | Will Gina Raimondo win the 2028 Democratic presidential nomination? | 0.0075 | 0.9925 | yes | 0.0050 | -0.0025 | NoTrade | 0.78 | decision_not_executable | 8 | 19 | wire_or_major |  |
| 50 | Will Jasmine Crockett win the 2028 Democratic presidential nomination? | 0.0065 | 0.9935 | yes | 0.0080 | 0.0015 | NoTrade | 0.55 | decision_not_executable | 8 | 16 | wire_or_major | low_confidence |

## 1. Will USA win the 2026 FIFA World Cup?

- Top market ID: `558943`
- Condition ID: `0xcdb1f0400949238a63d3e88243d2ada08cd9c2a71985ced9f0cfd5e66354cf90`
- YES/NO price: `0.0265` / `0.9735`
- Duration: `84344 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/cefe7a9b-65ca-48ac-aedf-ce242954751f.json`

### Market Selection
- Selected ID: `558943`
- Selected condition: `0xcdb1f0400949238a63d3e88243d2ada08cd9c2a71985ced9f0cfd5e66354cf90`
- Selected question: Will USA win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `USA, United States men's national soccer team, 2026 FIFA World Cup, World Cup winner, 2026`
- Queries:
  - USA win 2026 FIFA World Cup prediction market
  - United States 2026 FIFA World Cup winner odds
  - 2026 FIFA World Cup winner market USA
  - USMNT 2026 World Cup chances
  - Will USA win the 2026 FIFA World Cup

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| USA win 2026 FIFA World Cup prediction market | 10 | 60 | news:ok(15), reddit:ok(1), truth_social:ok(25), x:ok(20) |
| United States 2026 FIFA World Cup winner odds | 10 | 70 | news:ok(25), reddit:ok(3), truth_social:ok(25), x:ok(20) |
| 2026 FIFA World Cup winner market USA | 10 | 40 | news:ok(16), reddit:ok(4), truth_social:timed_out(0), x:ok(20) |
| USMNT 2026 World Cup chances | 10 | 62 | news:ok(15), reddit:ok(8), truth_social:ok(25), x:ok(20) |

### Evidence Quality
- Results: `40` total, `40` dated, `37` fresh within 7d, `40` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-06-11T20:06:00+00:00` to `2026-07-03T01:09:00+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=2, subject_specialist=1, market_data_or_odds=27, aggregator=3, social=6, unknown_or_secondary=1`
- Top publishers: `x.com=11, FOX Sports=8, USA Today=5, Yahoo Sports=3, Goal.com=2, Squawka=2, The New York Times=2, Bergen Record=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-07-02T17:59:00Z | United States vs. Belgium 2026 World Cup odds: Americans in a toss-up to make quarterfinals - The New York Times | https://news.google.com/rss/articles/CBMikwFBVV95cUxPQkoyVnFtRzhFRXh5Y19SR1JQbTd0d2ZOM3BDYm9iQjBKbng5eVIzdzFCN3g5UGZrdExIdXhHckY5aUhFR3pHdWRfMThIVThfX2hGNnNzaWV4U2lqQy1BMk1BTHozYklNNS1sSnlDdi1zd05ReXVCaGx3OXpqZjJaamZnMmZvQnlYWWdQckJQNGFVR1E?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-03T00:56:00Z | The USMNT are on the rise: Re-ranking the 48 World Cup teams after day 21 - The Athletic - The New York Times | https://news.google.com/rss/articles/CBMihwFBVV95cUxPdEVvWWlYZURjWm91RmNiUkpZUUtPWnV2aXhQMENGQzhaOGFIcDFzbmNfaWRINWNMd2oyTGhKSTJfWVFhT2NwdkVfZWVwVUN4NHVZSC1Gb3JIQy1XWFZFaDd4T3RkRm4ycGgwbnZ2aDU5cHdUdFBQU3lJWEMwd2VvZ0tUVkhtQ00?oc=5 |
| news | Sports Illustrated | subject_specialist | 2026-07-02T11:10:57Z | Supercomputer Predicts USMNT’s 2026 World Cup Finish After Reaching Round of 16 - Sports Illustrated | https://news.google.com/rss/articles/CBMikgFBVV95cUxQUXBRUzVtX1pDWmNrcmRFb2xvSXI2ZTRNeVFfMnpyWEhWOEZDSUJsSF9CNEgtdmxzWG5VaWZySWhyMTNXOERfUWVUY1gyNk9UUTh4TTB0Y201bXkwcXdva2tsQ3M0NUQ0MWIzMl84MWlWYjh6RjR6Q3hBWG1XYTVRaV9POGhpTGhaUUx0NGFtRHlZdw?oc=5 |
| news | Yahoo Sports | market_data_or_odds | 2026-07-02T17:06:35Z | World Cup 2026, odds: USMNT opens as small favorite vs. Belgium in Round of 16 - Yahoo Sports | https://news.google.com/rss/articles/CBMi1AFBVV95cUxPV3Y5c1ZJVFlfMGM3VG1tVU5EQlAzTGxvMmNCWGRCSnB5QklsSEVXbEQ2NXNIby1rdmlBVTVUcl95bDdQNGxHTThJVE1xX2U0Wmo5S3UtREVpOEZoelhILWdfLXV5MGlkR0ZqTTEzdXR1eXZNdVZFa25uM1FncXlhZVdWLWtHZS1odlA2U3VEbVE2cTZ2R1lWZnpqY3BjRnZpejhoV00xRThhYjgyZkxtZFFtRUViU2R0R3B4aXNmZkhhd3pzSXg4U3RmdDNrWVF4WWxFaw?oc=5 |
| news | FOX Sports | market_data_or_odds | 2026-07-02T04:47:06Z | 2026 World Cup Odds: USMNT Generating Record-Breaking Soccer Handle - FOX Sports | https://news.google.com/rss/articles/CBMiqwFBVV95cUxOQU9weDA1MGJCYlZZZmZYYi1SZGNnS3A4a3hNS040MHpRQUpzRkFtRmM2NkFpUkpPT3lJSTFId2NEcGRrMEFycW04RU1JS2VEekVXbXllSERuemp1QnVEanpUT2NSWmRrcHN3eklUNWVPSGhoNFU1YzdDS1NLVmo4RDBTNnk3OVQ4U0dGckFVWnBVQlptQ1JSamlYNmxmaWNhcVdfUzNPbW9HUGPSAasBQVVfeXFMT2pNYmM2Q2c0V1Y0SFhSdERhbFF2Yklud2x6aUM0MjBRemRvQlRHeFJBYnRTYmxLaWVfaHdBWHFUQXJOTWtJRldxXzdQRFh2MkFXV1h0RDRmak81cjVMdk1mc01PT1JPUWk2WC1GaTB1OEdVejlDc0VucHpwZW4xcVdpQnNhSXJNSjFmNDROTFBYVlVCdThNc2VtNTNEZk5uNXppaGtmellFaFB3?oc=5 |
| x | x.com | market_data_or_odds | 2026-07-01T14:10:00Z | #USA vs #Bosnia and Herzegovina #Kalshi Deep Dive Scan Generated: 2026-07-01 06:37 PT  ## Market Snapshot - Match: USA v | https://x.com/Alfred3o3/status/2072321885426294915 |
| x | x.com | market_data_or_odds | 2026-07-02T23:13:00Z | What are Mexico's odds of winning the FIFA world cup tournament? This from ChatGPT..... Mexico's odds of winning the 202 | https://x.com/vbboyd/status/2072820940031824270 |
| news | The Big Lead | market_data_or_odds | 2026-07-02T17:48:26Z | Updated 2026 FIFA World Cup championship odds ahead of USA-Belgium - The Big Lead | https://news.google.com/rss/articles/CBMiaEFVX3lxTE9nQ1NsQ1dzcm9DMDVueUhPWXlFM2RvZzR2czBxVXlGbWF4X2RCcVRnakFpYlhOZk1DVjkzNUIyQy1DUTlEZTIzZU9TX0JKdjI5MVVJWmdUWHk1cVgxTUZqbXpmRVVWNUU3?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0350`
- Confidence: `0.6000`
- Edge: `0.0085`
- Reasoning: USA have advanced to the knockout stage and are being priced around a toss-up or slight favorite against Belgium, which modestly improves their title chances. However, winning the World Cup still requires multiple additional knockout wins against likely elite opposition. The market price of 2.65% is not far from a conservative estimate around 3.5%, leaving far less than the required 8 percentage-point edge for a capital-preservation trade. No trade is warranted.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.035,
  "market_probability": 0.0265,
  "edge": 0.0085,
  "confidence": 0.6,
  "reasoning": "USA have advanced to the knockout stage and are being priced around a toss-up or slight favorite against Belgium, which modestly improves their title chances. However, winning the World Cup still requires multiple additional knockout wins against likely elite opposition. The market price of 2.65% is not far from a conservative estimate around 3.5%, leaving far less than the required 8 percentage-point edge for a capital-preservation trade. No trade is warranted.",
  "timeline_summary": "Post-event evidence indicates USA have reached the Round of 16; current pre-event odds for USA vs Belgium describe the matchup as close, with USA a small favorite or toss-up. There is no decisive post-event evidence about the overall tournament winner.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Evidence is largely odds-based and from aggregators/secondary betting roundups; current information is useful but not decisive for the outright title market.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "United States vs. Belgium 2026 World Cup odds: Americans in a toss-up to make quarterfinals - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMikwFBVV95cUxPQkoyVnFtRzhFRXh5Y19SR1JQbTd0d2ZOM3BDYm9iQjBKbng5eVIzdzFCN3g5UGZrdExIdXhHckY5aUhFR3pHdWRfMThIVThfX2hGNnNzaWV4U2lqQy1BMk1BTHozYklNNS1sSnlDdi1zd05ReXVCaGx3OXpqZjJaamZnMmZvQnlYWWdQckJQNGFVR1E?oc=5",
      "summary": "Major-source odds coverage says USA are roughly a toss-up to advance past Belgium into the quarterfinals, supporting a non-negligible but still modest title chance."
    },
    {
      "source": "news",
      "title": "The USMNT are on the rise: Re-ranking the 48 World Cup teams after day 21 - The Athletic - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMihwFBVV95cUxPdEVvWWlYZURjWm91RmNiUkpZUUtPWnV2a...
```

## 2. Will Mexico win the 2026 FIFA World Cup?

- Top market ID: `558945`
- Condition ID: `0x5ccfe1b69a582d2985db08a8481a0d74c314b1fce9b4711ae2efb2c6467fe6aa`
- YES/NO price: `0.0360` / `0.9640`
- Duration: `79078 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/105185bf-9898-476b-bba0-77d242eaee1b.json`

### Market Selection
- Selected ID: `558945`
- Selected condition: `0x5ccfe1b69a582d2985db08a8481a0d74c314b1fce9b4711ae2efb2c6467fe6aa`
- Selected question: Will Mexico win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Mexico, 2026 FIFA World Cup, FIFA World Cup winner, Mexico national football team, 2026 World Cup champion`
- Queries:
  - Mexico win 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup winner Mexico odds
  - Mexico national team 2026 World Cup chances
  - 2026 FIFA World Cup champion betting odds Mexico
  - Will Mexico win the 2026 World Cup

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Mexico win 2026 FIFA World Cup prediction market | 10 | 60 | news:ok(15), reddit:ok(1), truth_social:ok(25), x:ok(20) |
| Mexico national team 2026 World Cup chances | 10 | 72 | news:ok(16), reddit:ok(12), truth_social:ok(25), x:ok(20) |
| 2026 FIFA World Cup champion betting odds Mexico | 10 | 45 | news:ok(15), reddit:ok(1), truth_social:ok(25), x:ok(5) |

### Evidence Quality
- Results: `30` total, `30` dated, `29` fresh within 7d, `30` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-06-14T12:57:00+00:00` to `2026-07-03T01:09:00+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=2, subject_specialist=1, market_data_or_odds=16, aggregator=7, social=4`
- Top publishers: `x.com=7, Yahoo Sports=3, CBS Sports=2, FOX Sports=2, New York Post=2, Squawka=2, USA Today=2, WFIN=2`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-07-02T22:31:47Z | 2026 FIFA Men's World Cup: How Mexico made the Round of 32 - The Athletic - The New York Times | https://news.google.com/rss/articles/CBMitwFBVV95cUxQbmZ6bUdRUXBFOHRGcHlSMWZhLXZqVFRNeWxMSDJEX2pXMDd3NURxU2Nxa2Zmd2IwYjVZYl9qQk5NalozY092Z0R3MnI0S3NVZ3QxLVYwRXN6bTk2Mi1YaWNDWURhNnEtU2ZRc2Y1Wmh5OVA3aGNEcm94VzBXWlRZTmF6SUItOWZXYXYtSlhoNUJGNWR2bDlfWDFyWWNSeFhBdnZIMnBYYXRXaXItemFTY2t0b3hpcm8?oc=5 |
| news | BBC | wire_or_major | 2026-07-01T05:38:14Z | World Cup 2026: Mexico rampant at Azteca - could England be next in last 16? - BBC | https://news.google.com/rss/articles/CBMiZ0FVX3lxTE8wWHBYS1VzT0pDeW5OZjc5RnFUazZiZzRneVVHRklZTzJOeTRrZzhDcXJHRHU3bE5YekhmRHljTWM5Sk5VdmxIb3BjeTZIZ1lFWk4zQUtsbTJnZ0VfRmFJOENYNWt1THM?oc=5 |
| news | Sky Sports | subject_specialist | 2026-07-02T23:31:44Z | World Cup 2026 bracket and knockout fixtures - who's facing who in the last 32 and route to final - Sky Sports | https://news.google.com/rss/articles/CBMi4wFBVV95cUxQT19ocmJUWUVZaUEzcVViay1mMlJvdEd5R0hCaFdEVG5NRzFNQUE0VkhhQXJRNjJCZXZiTmVGZUM0ZUFuYVV5RFMyOTExM2xYeC03YXRqTzhQajhWcWlCTHdKMnpRSFFMbUpBN1NvUGlfdDJGLU5KV1F1Ql9JWUgyR0xSZS10VGdxalNhaXUxQXliYk1FWmV5Tm1qdy1VRDZTWDYwSjhVM05PS1NOWUJmbDZiZFQ3bmlNdENuV04yV0JFVzdDaUVnWDdVcERtU05VUlNoVFJlRFNVejJxUVFMOEx5WQ?oc=5 |
| x | x.com | market_data_or_odds | 2026-07-02T23:13:00Z | What are Mexico's odds of winning the FIFA world cup tournament? This from ChatGPT..... Mexico's odds of winning the 202 | https://x.com/vbboyd/status/2072820940031824270 |
| news | DraftKings Network | market_data_or_odds | 2026-07-01T23:40:00Z | Opening odds for England vs. Mexico in the FIFA 2026 World Cup - DraftKings Network | https://news.google.com/rss/articles/CBMiqgFBVV95cUxOMGpTOHRoMWN6cWFGaHlFbWQ4WGNLMlFXVkdpaEozaURjODVubTRpYUZWNGw3VUZ3dVk1dlFIYjJHdUp0QUo4cGJkVTA1OFhvVmd0dXZBYXVXTHdtRWJrZGpEek56R3Y2WXhsajY1YU56aUJTaXExcFgzYWExUjlUYTVnZU11WHA3QS1sUVpBTFI2MVFQUWpoR0RndlRVVlFOenFva1dEd0xBdw?oc=5 |
| x | x.com | market_data_or_odds | 2026-06-30T17:28:00Z | #Mexico vs #Ecuador #Kalshi Deep Dive Scan Generated: 2026-06-30 10:21 PT  ## Market Snapshot - Match: Mexico vs Ecuador | https://x.com/Alfred3o3/status/2072009472059560090 |
| news | Yahoo Sports | market_data_or_odds | 2026-07-02T03:40:00Z | 2026 World Cup betting: Odds for every knockout stage team to win it all - Yahoo Sports | https://news.google.com/rss/articles/CBMizwFBVV95cUxPZl9mR3RjMlRHVi1lOTltdWtfbkthQWdBdVZUOGhrYWdWNHVDbGdjOXhzQ2tqaFhsb1llTUJCYU43V2J2NWstSTBqV0U5bldtWUhpZFVmT3R0MHRhUVRQdmlWSGVVcDNqV1pHaGhUVkI2M1FId0hoRkVjMzc1ZkpidW51UnJmVVBRa1ZNYkloY3psaUdMVXMyeXM0NmhqVzluckFKcl8taHVmNEwxeWZNTkg5d0lySlBuNVRPU192dmR0ZDJLNVkyUGhkUGx6anc?oc=5 |
| news | WFIN | market_data_or_odds | 2026-07-01T22:55:49Z | 2026 World Cup Odds: Mexico Opens As Underdog vs. England In Round of 16 - WFIN | https://news.google.com/rss/articles/CBMioAFBVV95cUxNNHBCRzNFa2I3SUhFTU14R3hpZDg4blBhVDJpOUtQenFYeHpEc3ZRZjRWYVNwRGVtNlh2XzVUQzZCQ3o3QXdyNUlwVUdPVVJrNGdGdFJ2M01ZMkh6VFNvdHMtV204Y1JnWEN4eW04dVZoMExJSlZ0YkZ0OTAwQzJoQ2FKRjhUVVBzOE0zOFR2UUdWanU1MVdmRUtNcUJJSnJw?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0300`
- Confidence: `0.6200`
- Edge: `-0.0075`
- Reasoning: Mexico appears to still be alive in the knockout stage and has performed well, but the current high-quality evidence does not establish a materially higher title probability than the market. Mexico is reportedly set to face England and is described by odds sources as an underdog, making an outright World Cup win still a low-probability outcome. The market YES price of 3.75% is close to a conservative estimate around 3%, leaving no capital-preserving trade edge on either side.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.03,
  "market_probability": 0.0375,
  "edge": -0.0075,
  "confidence": 0.62,
  "reasoning": "Mexico appears to still be alive in the knockout stage and has performed well, but the current high-quality evidence does not establish a materially higher title probability than the market. Mexico is reportedly set to face England and is described by odds sources as an underdog, making an outright World Cup win still a low-probability outcome. The market YES price of 3.75% is close to a conservative estimate around 3%, leaving no capital-preserving trade edge on either side.",
  "timeline_summary": "Newest useful evidence is post-event reporting from July 1-2 indicating Mexico advanced from the Round of 32 and is moving into a matchup with England in the last 16. Current odds/prediction articles are mostly pre-match or betting-market context, not decisive evidence of Mexico being undervalued to win the tournament.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Evidence is a mix of major outlets, odds articles, and aggregators; no official bracket/odds source or decisive current outright pricing is provided, and one aggregator headline appears inconsistent.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "World Cup 2026: Mexico rampant at Azteca - could England be next in last 16?",
      "url": "https://news.google.com/rss/articles/CBMiZ0FVX3lxTE8wWHBYS1VzT0pDeW5OZjc5RnFUazZiZzRneVVHRklZTzJOeTRrZzhDcXJHRHU3bE5YekhmRHljTWM5Sk5VdmxIb3BjeTZIZ1lFWk4zQUtsbTJnZ0VfRmFJOENYNWt1THM?oc=5",
      "summary": "BBC indicates Mexico advanced and is performing strongly, with England potentially next in the last 16."
    },
    {
      "source": "news",
      "title": "2026 FIFA Men's World Cup: How Mexico made the Round of 32 - The Athletic - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMitwFBVV95cUxQbmZ6bUdRUXBFOHRGcHlSMWZhLXZqVFRNeWxMSDJEX2pXMDd3NURxU2Nxa2Zmd2IwYjVZYl9qQk5Naloz...
```

## 3. Will Morocco win the 2026 FIFA World Cup?

- Top market ID: `558963`
- Condition ID: `0x37a6de1b21803e5f3fb1965116218215d79963af4f7e51659696366267a63a03`
- YES/NO price: `0.0235` / `0.9765`
- Duration: `90418 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/2ea2e881-64d4-41a5-ae0f-a8fb5727abfe.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558963`
- Selected condition: `0x37a6de1b21803e5f3fb1965116218215d79963af4f7e51659696366267a63a03`
- Selected question: Will Morocco win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Morocco, 2026 FIFA World Cup, FIFA World Cup winner, Morocco national football team, World Cup 2026`
- Queries:
  - Morocco 2026 FIFA World Cup winner prediction market
  - Will Morocco win the 2026 FIFA World Cup odds
  - 2026 FIFA World Cup outright winner Morocco odds
  - Morocco national team World Cup 2026 chances
  - FIFA World Cup 2026 winner market Morocco

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Morocco 2026 FIFA World Cup winner prediction market | 10 | 58 | news:ok(16), reddit:ok(3), truth_social:ok(25), x:ok(17) |
| 2026 FIFA World Cup outright winner Morocco odds | 10 | 45 | news:ok(25), reddit:ok(0), truth_social:ok(25), x:ok(2) |

### Evidence Quality
- Results: `20` total, `20` dated, `18` fresh within 7d, `20` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-06-19T15:58:00+00:00` to `2026-07-02T22:27:00+00:00`
- Best source tier: `subject_specialist`
- Source tiers: `subject_specialist=1, market_data_or_odds=14, aggregator=5`
- Top publishers: `Squawka=8, Crypto Briefing=4, x.com=2, AL.com=1, FOX Sports=1, June 19, 2026  Generated: 2026-06-19 08:45 PDT   Match: Scotland vs Morocco   Competi=1, Sports Illustrated=1, USA Today=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | Sports Illustrated | subject_specialist | 2026-06-28T11:50:00Z | Supercomputer Predicts 2026 World Cup Winner After Group Stage Concludes - Sports Illustrated | https://news.google.com/rss/articles/CBMinwFBVV95cUxQZ2xUYldoRElobzBZeWJCRjljV3lieWVuWjJOOGRzS3B6enAyYnhnX3VjS0t1ejJJdWp3ZVVPNHZUMTVPNnIzMFF1ellmWlNMYjFaZzJrcGtoT3M1LVZUQV9CcDM5b0VGbHJKMlFDVXFPODhWaHZQSVhmcU1nVC0zRTJ1a0VjTFhHU1puNWFYdGtQN3F0V1prUGFWcEZMNW8?oc=5 |
| news | Squawka | market_data_or_odds | 2026-07-01T18:34:34Z | World Cup 2026 winner odds: Latest outright odds after Germany's round of 32 exit - Squawka | https://news.google.com/rss/articles/CBMihgFBVV95cUxPb0oxbGg2ZkN2NDQ1VGtpbi15a3pyTWN2emFlQTltaUhyQU1BSk9iWDZUVmczZXNYV3EtaXNyT3FkcU9BMktDNDI0ZVlGelVnc3NBNGlGNjRTNW1vQ2d0VGliWGc3cFNKa3VIMjd3Y2VOYktIQmdJUnQybkZIRXJ1M3piZGpFZw?oc=5 |
| news | Squawka | market_data_or_odds | 2026-07-02T21:25:48Z | Morocco to win World Cup 2026 odds: Latest ouright odds after Netherlands victory - Squawka | https://news.google.com/rss/articles/CBMihAFBVV95cUxPdWRsQ3BGbWxfbG14R0hMZ2xSM0RFVDY2UTdNX1ZnUmNYRjA3Y3ZyQ3ZzQjJrWDE4Qy1qTjZfVkFVQl9MT214LUl6eGlZWW9OY3ZJWTdSMlFDZlF4SnhvZUVhWGtEaHJPYlpOV1RTdmRMMkFITFl3NF9ob3d1NE82cW1RaVo?oc=5 |
| news | Squawka | market_data_or_odds | 2026-07-02T09:06:56Z | Belgium to win World Cup 2026 odds: Outright odds, top goalscorer & odds to win group - Squawka | https://news.google.com/rss/articles/CBMihgFBVV95cUxNODcxZHgxeTF4RHd1ZXlYSmhhWHJXTVlmc25XYU1kRzFjMTdodEdrLVJyajl5RmZ0UVNHbV9yUU5ZMlRwTHRXYmUtUlBXRkJzVzZHMllvX3ZZZ3R5MVZGOTFYR3BKcGIyeldkVHlUUW5oSHdiakd1OHNjeTdlWEhGeklCZmhGZw?oc=5 |
| news | Squawka | market_data_or_odds | 2026-07-02T08:46:05Z | Brazil World Cup 2026 outright odds: Latest prices after Selecao make final 16 - Squawka | https://news.google.com/rss/articles/CBMigwFBVV95cUxOUFJjMm02VnZSblFieDFtcjZfSkVEMDdSTUdYQVpuZHp1THg0NmxhWkxIYnc5M1A1cDZLQXJ5WjJ5X0VPbXd0V1JIOW8tTGY5cHJSUXVyZ19IekJMenBkeXNpTDR5R2hyejc0V0NkVkk5QUpiWHdvZE5XV09OT2wzNjRsMA?oc=5 |
| news | Squawka | market_data_or_odds | 2026-07-02T09:10:03Z | Iran to win World Cup 2026 odds: Find outright odds, top goalscorer & odds to win Group G - Squawka | https://news.google.com/rss/articles/CBMijgFBVV95cUxPQkh6RHQ4YnVUVTZNMFZKU1dBR3c4UzFfT0dyb0NySmQtTXRISkFaQ3U1Q0Q0eV90eTBFbjBzNlVuUk15SjBPSjRySkx3c1UzdTBEM2VJWWhQcXNWYVlZQk0yVWwtMWtlQnhlY1ZWclYzOUo0STZVaTYwcUhpbnBqLW5VM21fcEVNZU9tdVln?oc=5 |
| news | Squawka | market_data_or_odds | 2026-07-02T08:42:11Z | Cape Verde odds to win World Cup 2026: Outright odds on Blue Sharks to lift the trophy - Squawka | https://news.google.com/rss/articles/CBMijAFBVV95cUxQNXRNTzhfYm1sNHhCNWFackZuVXo4Q1VyRUx4eDZEM25KQXFHNXdZOWlCYUJ2MXlVR1h2bjIwNEo2T05HRUlKRkpkU3BBMjBSbHhLZzQwMGY2bXoySDltUm5xZThzVDNLVkVFTTcycjRkdExWcXpMOEtDVk5BWktCbVBiNG5ZcXU3ZnRCQg?oc=5 |
| news | FOX Sports | market_data_or_odds | 2026-07-02T22:27:00Z | 2026 World Cup Odds: France Strengthens Grip As Favorites; Spain, USA Rise - FOX Sports | https://news.google.com/rss/articles/CBMieEFVX3lxTE1mZHhGU0hWQmRpVVU0UUlEYmduSkxhVk94dGg5eEctenMzUjlHblB6TzBrLVBIUUwtZjk0UHJsVkVlVk5jUkpmSWlHTEtjWXV3T3EwR0IwT3dxSTVFYmtkclotWURpQXpOVVNvdnJRcllpNEFqbTMzONIBeEFVX3lxTE40aldNZG1OMF8tZU4tVURfWkFsSUhPTFJBVjlxUnFYSDIwaEdZbGV0ZDVMZXBFV0tzQ0tDVXZEbngyYW5vM0JSU2RLX2pLNk1TZjd5bVFIR3JBQjhWc2l1clFNMTRYYWxLR3dheWNtT1lQaXhoTk40OA?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0300`
- Confidence: `0.5500`
- Edge: `0.0065`
- Reasoning: Morocco appears to still be alive and has reached at least the knockout stage, which supports a nonzero chance above pre-tournament longshot levels. However, the available evidence is mostly odds roundups, aggregators, and secondary sources, with no official bracket confirmation or high-quality quantitative model giving Morocco a clearly mispriced title probability. At a 2.35% YES price, my estimate is only modestly higher, far below the 8 percentage point conservative trading threshold. Buying NO is also not attractive because the estimated NO probability is below the 97.65% NO price. Capital preservation favors no trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.03,
  "market_probability": 0.0235,
  "edge": 0.0065,
  "confidence": 0.55,
  "reasoning": "Morocco appears to still be alive and has reached at least the knockout stage, which supports a nonzero chance above pre-tournament longshot levels. However, the available evidence is mostly odds roundups, aggregators, and secondary sources, with no official bracket confirmation or high-quality quantitative model giving Morocco a clearly mispriced title probability. At a 2.35% YES price, my estimate is only modestly higher, far below the 8 percentage point conservative trading threshold. Buying NO is also not attractive because the estimated NO probability is below the 97.65% NO price. Capital preservation favors no trade.",
  "timeline_summary": "Newest relevant evidence from July 2 is post-group-stage / knockout-stage coverage: Morocco odds after a Netherlands victory, Canada vs Morocco round-of-16 preview, and general World Cup outright odds showing France as favorite. These are current but mostly betting/aggregator signals rather than decisive official results or strong model outputs.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Evidence is mostly aggregators, betting odds articles, and secondary coverage; no official or high-quality decisive source establishes a strong pricing edge.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Morocco to win World Cup 2026 odds: Latest ouright odds after Netherlands victory",
      "url": "https://news.google.com/rss/articles/CBMihAFBVV95cUxPdWRsQ3BGbWxfbG14R0hMZ2xSM0RFVDY2UTdNX1ZnUmNYRjA3Y3ZyQ3ZzQjJrWDE4Qy1qTjZfVkFVQl9MT214LUl6eGlZWW9OY3ZJWTdSMlFDZlF4SnhvZUVhWGtEaHJPYlpOV1RTdmRMMkFITFl3NF9ob3d1NE82cW1RaVo?oc=5",
      "summary": "Recent odds-focused coverage indicates Morocco remains relevant in the outright market after a Netherlands-related result."
    },
    {
      "source": "news",
      "title": "Morocco advances to 2026 World Cup Round of 16...
```

## 4. Will Croatia win the 2026 FIFA World Cup?

- Top market ID: `558976`
- Condition ID: `0xe5bd80313b8859e3f5761568ac9498866ea9d4419e4d1b6a877a9a9bd2754cb4`
- YES/NO price: `0.0005` / `0.9995`
- Duration: `88693 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/1ead8b17-1d03-43ee-9a9e-0249296b16c4.json`

### Market Selection
- Selected ID: `558976`
- Selected condition: `0xe5bd80313b8859e3f5761568ac9498866ea9d4419e4d1b6a877a9a9bd2754cb4`
- Selected question: Will Croatia win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Croatia, 2026 FIFA World Cup, World Cup winner, Croatia 2026 World Cup, FIFA World Cup 2026`
- Queries:
  - Croatia 2026 FIFA World Cup winner prediction market
  - Will Croatia win the 2026 FIFA World Cup odds
  - 2026 FIFA World Cup winner Croatia odds
  - Croatia World Cup 2026 betting odds
  - FIFA World Cup 2026 outright winner markets Croatia

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Croatia 2026 FIFA World Cup winner prediction market | 10 | 40 | news:ok(15), reddit:ok(3), truth_social:ok(25), x:timed_out(0) |
| Will Croatia win the 2026 FIFA World Cup odds | 10 | 51 | news:ok(15), reddit:ok(5), truth_social:ok(25), x:ok(8) |
| 2026 FIFA World Cup winner Croatia odds | 10 | 51 | news:ok(15), reddit:ok(4), truth_social:ok(25), x:ok(10) |
| Croatia World Cup 2026 betting odds | 10 | 60 | news:ok(15), reddit:ok(3), truth_social:ok(25), x:ok(20) |

### Evidence Quality
- Results: `40` total, `40` dated, `38` fresh within 7d, `40` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-06-17T19:15:00+00:00` to `2026-07-03T01:09:00+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=7, subject_specialist=1, market_data_or_odds=23, aggregator=6, social=3`
- Top publishers: `The New York Times=6, CBS Sports=5, FOX Sports=5, x.com=5, AL.com=3, Yahoo Sports=3, 16.7% •🏴󠁧󠁢󠁥󠁮󠁧󠁿 Englan=1, Al Jazeera=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-07-02T19:11:11Z | 2026 FIFA Men's World Cup: How Croatia made the Round of 32 - The New York Times | https://news.google.com/rss/articles/CBMiuAFBVV95cUxQOTMyMTlhcWlXTjdSTVRjODk4bVk0b1pTLXZVNEREY2wtRXhvdjhldXBhdGFqbGcxYi1LaDY5R1BTMzUzTXQ3cllxMWxVV0pjbElwTTZNckwyS28tNUV4dng2NTNYLUpfaC1DMzJpVEgwRUJ0TmtZOWZuaERpS24zVjNuY0VndUtoMlFpTzV6VS1LcGJGcUdSYzBULUM0T0Y2SEMwWlM0cW9UTnBDS0hwRGF2NTdsUmRt?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-02T23:49:32Z | 2026 FIFA Men's World Cup: How Scotland missed the Round of 32 - The Athletic - The New York Times | https://news.google.com/rss/articles/CBMiugFBVV95cUxQNk5Yc2V3bGxEbExjVVhNb0oyUDVqNmxadWQ5RGFySUJzYnIwejJ1SGlMOXRoS21aNWFzR1ZHLS1rZmdZdUdYZVY3NEhBS25xbl9zamhjU1NzRnduSUlCYndvdHZTX2hfMll2WkN2N3JIcFNra3B0N1M1Y0did29oN3pkdW9FcTRVTlJFcnh1SEx6TnVobUljeHkzQ3hnVngxS2FRWkVMc1ZPODBwWHV0UUM2X3Z6ZnRDS3c?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-02T23:57:55Z | 2026 FIFA Men's World Cup: How Bosnia/Herz. made the Round of 32 - The New York Times | https://news.google.com/rss/articles/CBMizAFBVV95cUxNN1Rya1BBWExFa25wVDhWaWg2REFobEdGMEczTGJSMnd1VDcwQWxsN0c3b0ItNmUxdjRiRWRNNWNUdk5QbktzbURYd1BwRWtpd1JEQjA4UFVOTkJvVURVYlYtbVJBZHdxbk9wVWRoZ3lOQXZuQmJlRkZicUhGTk5kTFBvU3JYVDZiSk1PYXRmOXh4R1J5RUtDcGc4VGhZTGhtVWhaeUZGYlQxLWdFM3B6SFFVdTVWbXdCMFRuS2hHVl9mUWpad0Z0c2h3YUk?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-02T23:49:32Z | 2026 FIFA Men's World Cup: How Scotland missed the Round of 32 - The Athletic - The New York Times | https://news.google.com/rss/articles/CBMiugFBVV95cUxQNk5Yc2V3bGxEbExjVVhNb0oyUDVqNmxadWQ5RGFySUJzYnIwejJ1SGlMOXRoS21aNWFzR1ZHLS1rZmdZdUdYZVY3NEhBS25xbl9zamhjU1NzRnduSUlCYndvdHZTX2hfMll2WkN2N3JIcFNra3B0N1M1Y0did29oN3pkdW9FcTRVTlJFcnh1SEx6TnVobUljeHkzQ3hnVngxS2FRWkVMc1ZPODBwWHV0UUM2X3Z6ZnRDS3c?oc=5 |
| news | Al Jazeera | wire_or_major | 2026-07-02T10:47:04Z | FIFA World Cup: Portugal vs Croatia prediction, schedules, round of 16 race - Al Jazeera | https://news.google.com/rss/articles/CBMisgFBVV95cUxOYjlxVFgzMjFPSU42NG5HR09KSDFyUF95cFFCTGNCdWYwSGYxbXJvc2xtc24xczR3aDV2eFFBR3V1TWlRemVYMlpfeXF6dFpoVUl2TFEtbnNOcFBMWFFqSUlvUlRJa0x4cVBnWk5XRVdrcEhOeWhlUHJwdElScU1RekpoY20xOTFNbmFXakFiQ0p6NUtSdGNnQUwyTlI2MUR5NVFxcW9mOVY1VVptQmZmWExn0gG3AUFVX3lxTFBsbDhnOGoxNUV4dmNacHgxTk1HN2pLSTJIbUhDY3IxV1g2M0RiWUJ0dHdHaFNWR2pKVE9wdGlxaEtYMG4wTHVCcGIzLTZCcDVfWEZ5WXZLbXVQUm9EUEEzbHBCclJlMXZ1NHY4UG5vQU1JOXd4NUxOeUVtWU43THk1N3VFZjRZNVpKX091T1RzQmJ0bGRKa2lzdkJRcUNUV1FRZDA3WGk2VWZtRUxzRWxjejBwMEcxNA?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-02T18:45:43Z | World Cup predictions, round of 32: Portugal vs Croatia, Spain vs Austria and rest of matchday 22 - The New York Times | https://news.google.com/rss/articles/CBMijwFBVV95cUxPNzhIWjBXNEo3Z0JOaDltTG05VFZoeVRZT1paVjRPTEM4QzZua1k5bHhnZTR5UFNNRzEzb0xtdjh6YjU0S29qSTBZYWdsQW40VDhEbUU0NTJJNEU5V0ZoaVhvN0Z6eG5Mam9GdUdSQ3ZKTVppa1BQejJlV1JoSXhoaXNtTDRJcEktQllSLTZMVQ?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-02T12:15:48Z | World Cup odds, picks for Thursday’s knockout games including Spain and Portugal - The New York Times | https://news.google.com/rss/articles/CBMikgFBVV95cUxQbjRRcHg1RzFEYUVfM0lybWpWNDFTOGlPcGsyUkFydGFpWEpaRGEzY0Q5dzBiX3FyRU5tN1hoSEhiUEsyT21DNjU2bHBRaE1fSm1XRnFDdHIxcWwya24xRHYzUXNweTRvREpkUXZwS054V3ZtVHNFWDMwWnBqWllJc0oyck9iRXZhdnQ4NlBhZVliUQ?oc=5 |
| news | Sports Illustrated | subject_specialist | 2026-06-28T11:50:00Z | Supercomputer Predicts 2026 World Cup Winner After Group Stage Concludes - Sports Illustrated | https://news.google.com/rss/articles/CBMinwFBVV95cUxQZ2xUYldoRElobzBZeWJCRjljV3lieWVuWjJOOGRzS3B6enAyYnhnX3VjS0t1ejJJdWp3ZVVPNHZUMTVPNnIzMFF1ellmWlNMYjFaZzJrcGtoT3M1LVZUQV9CcDM5b0VGbHJKMlFDVXFPODhWaHZQSVhmcU1nVC0zRTJ1a0VjTFhHU1puNWFYdGtQN3F0V1prUGFWcEZMNW8?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0000`
- Confidence: `0.6000`
- Edge: `-0.0005`
- Reasoning: The newest post-event evidence indicates Croatia lost to Portugal, which would eliminate Croatia from the World Cup and make a Croatia title impossible. However, the market YES price is already near zero and the NO price is 0.9995, leaving only about 0.05 percentage points of theoretical NO edge, far below the conservative trading threshold. With capital preservation as priority, there is no attractive trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.0,
  "market_probability": 0.0005,
  "edge": -0.0005,
  "confidence": 0.6,
  "reasoning": "The newest post-event evidence indicates Croatia lost to Portugal, which would eliminate Croatia from the World Cup and make a Croatia title impossible. However, the market YES price is already near zero and the NO price is 0.9995, leaving only about 0.05 percentage points of theoretical NO edge, far below the conservative trading threshold. With capital preservation as priority, there is no attractive trade.",
  "timeline_summary": "Croatia had made the Round of 32, with multiple pre-match prediction and odds articles on July 2. The newest relevant item, published July 3, is post-event and reports Portugal beat Croatia 2-1, implying Croatia is eliminated.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Newest decisive elimination report is from an aggregator/discovery source rather than an official FIFA or primary wire source.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Gonçalo Ramos' 94th-minute goal gives Portugal a 2-1 World Cup win over Croatia after Croatia's late tying goal is ruled out",
      "url": "https://news.google.com/rss/articles/CBMimwJBVV95cUxQVllTVXpORERpY3pEV0hsbGhRR3ZucHRhTXhKVGpyZ3VwLVB5djZTdi1GM3lNanBKV2c1OXhYdFVWVU9sMHEzSG5WdC1nX2xNRWV1di1RRnVSWERZVXYwX0hUeEpkc0tNS2p3TW1OSGQ3ZjByNHlPcFBZdTh3TnJoczNRdjd3XzhLMUdFdEZkWUtjdGlhQkdGWTBHVTNJdkNMZTZMTUh4VEcyVGlBN190ci1aMFhLdGdOTUxvR2xsYlpCd29Yb0xIX0V3TFRta3huVGRpZ09wMTItSXdqb0FudGFOZGt3NmZqUXQ0dGhpN0Q5RWVxZWR0QTRUcVVRaU9vcE45NjZFYzlRemJ3c1drTF94Nl8yalQtOTJB?oc=5",
      "summary": "Post-event report says Portugal defeated Croatia 2-1, which would eliminate Croatia from the knockout tournament."
    }
  ],
  "opposing_evidence": [
    {
      "source": "news",
      "title": "2026 FIFA Men's World Cup: How Croatia made the Round of 32",
      "url": "https://news.google.com/rss/articles/CBMiuAFBVV95cUxQOTMyMTlhcWlXTjdSTVRjODk4...
```

## 5. Will Paraguay win the 2026 FIFA World Cup?

- Top market ID: `558956`
- Condition ID: `0x675bba4df50fd123f7fbfbafa67e9b75f4092d85ce0f9148ce78fc945964c856`
- YES/NO price: `0.0015` / `0.9985`
- Duration: `115121 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/13521c41-40d6-4162-b810-cb98dae39de3.json`

### Market Selection
- Selected ID: `558956`
- Selected condition: `0x675bba4df50fd123f7fbfbafa67e9b75f4092d85ce0f9148ce78fc945964c856`
- Selected question: Will Paraguay win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Paraguay, 2026 FIFA World Cup, FIFA World Cup winner, Paraguay national football team, World Cup 2026`
- Queries:
  - Paraguay 2026 FIFA World Cup winner prediction market
  - Will Paraguay win the 2026 FIFA World Cup
  - 2026 FIFA World Cup outright winner odds Paraguay
  - Paraguay national football team World Cup 2026 qualification odds
  - FIFA World Cup 2026 winner market Paraguay

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Paraguay 2026 FIFA World Cup winner prediction market | 10 | 39 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:timed_out(0) |
| Will Paraguay win the 2026 FIFA World Cup | 10 | 74 | news:ok(30), reddit:ok(20), truth_social:ok(25), x:timed_out(0) |
| 2026 FIFA World Cup outright winner odds Paraguay | 10 | 42 | news:ok(19), reddit:ok(0), truth_social:ok(25), x:timed_out(0) |
| Paraguay national football team World Cup 2026 qualification odds | 10 | 43 | news:ok(19), reddit:ok(0), truth_social:ok(25), x:timed_out(0) |

### Evidence Quality
- Results: `40` total, `40` dated, `37` fresh within 7d, `39` recent within 30d, `1` older than 365d, `0` missing dates
- Time range: `2024-09-10T23:05:28+00:00` to `2026-07-03T01:18:00+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=3, subject_specialist=3, market_data_or_odds=13, aggregator=16, social=1, unknown_or_secondary=4`
- Top publishers: `FOX Sports=4, Squawka=4, AL.com=2, Crypto Briefing=2, ESPN=2, Juvefc.com=2, The New York Times=2, Bet.co.za=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-07-03T00:56:00Z | The USMNT are on the rise: Re-ranking the 48 World Cup teams after day 21 - The Athletic - The New York Times | https://news.google.com/rss/articles/CBMihwFBVV95cUxPdEVvWWlYZURjWm91RmNiUkpZUUtPWnV2aXhQMENGQzhaOGFIcDFzbmNfaWRINWNMd2oyTGhKSTJfWVFhT2NwdkVfZWVwVUN4NHVZSC1Gb3JIQy1XWFZFaDd4T3RkRm4ycGgwbnZ2aDU5cHdUdFBQU3lJWEMwd2VvZ0tUVkhtQ00?oc=5 |
| news | Reuters | wire_or_major | 2026-07-02T19:41:45Z | PREVIEW Soccer-France wary of Paraguay revenge mission amid World Cup hype - Reuters | https://news.google.com/rss/articles/CBMiqgFBVV95cUxNYXMxUTZkWkQwQjYyZThQUXQ3VEQwZ2hpTEQ0ejFPRl9EVlRla1lYbXdRWUtxTDBwYXZrbXNWZzRrQ0RVVFp2TXNQQWlWMUFHd0tmMTQ3MU5oMGNyZzlUUVNLZ3hCRGk4c2gtRGZWcDE0eXhyaFlILVVvcG1rUlNaNENMZUhscHVXX1M5bHRldEVaQXUtRmxRN3ZBSVlfTEdpb3g2ZEphQ1lqQQ?oc=5 |
| news | The New York Times | wire_or_major | 2026-06-30T07:00:00Z | In Paraguay, USMNT will find an unfazed, deep-feeling World Cup foe up for a fight - The Athletic - The New York Times | https://news.google.com/rss/articles/CBMikAFBVV95cUxNQThyWkZ1amlzRTFHTXZCeXpqbnRqOVFtN3o4VUNCcDRHUmFsU3M0azZJenBVUmVEbGgtV3VlcE94SXZ6X3JJV3pLekJIcVlhZzQ5ZEhrVVhVN1ZqanBNeWJsR0dXandxRExvTnRmVE80YWtZWFdUUzRMSDJDSDZPNkZqNDJyV0lnV0pDd2NGRkM?oc=5 |
| news | ESPN | subject_specialist | 2026-06-30T04:10:00Z | FIFA World Cup 2026 MD19 recap: Paraguay shock Germany, Brazil edge Japan in thriller, Morocco beat Netherlands - ESPN | https://news.google.com/rss/articles/CBMiygFBVV95cUxOSUxVdGVqOExSQVVlYWNUMVRnNUNDTjdQcmFPSHpzSVkzM21pNzZ4SU5uR1hxSDRYMHBXT1VIcnpKWkE2QjBWTXlHVUk4dGk1U3BXX1RPYzFOS2JXckFwc01walRzMVQwaG5ycFpKQkRVb3FRZFJaX1EzYU1iNWRmMVc4ZURUU1dqd3E3SEdYTzJiN2xpVGl3R29LeVdWTHE2dEdvbXc2LU1yWFBySXB4Mll3dXVtdkNXc3NwQU5UQmlaQTFHb3JaTmJ3?oc=5 |
| news | ESPN | subject_specialist | 2026-07-02T17:51:00Z | USMNT World Cup bracket scenarios, odds to advance, predicted path to knockouts - ESPN | https://news.google.com/rss/articles/CBMi2wFBVV95cUxPMFJWcEszMl9kNHQ0YVNDOTQ1RFRuRVJvdW9jT21DakVoQ21vWjZkVTc5eUE2Vi11ZHUwNEVwajVwYzVMRDFaWHNfZzNLb3dlQjRGRzFST0VnNk9VYk45RVVjQTdKZVZkRnlIaUJLd1QzbHhTUktkVEluclAwaEk5N3lzV0d5Y0VYYnJGclUwUFpsOXp4Mmg1NTBMbVc1MTJUaF95ZUk4SXY5aGlfNHJzY3lxUFR1SzlMSnRSUE5VdHMtSGhXUEUwZlBKZXRnQldQX0JEcUlsNEdwQ0k?oc=5 |
| news | Sky Sports | subject_specialist | 2026-06-26T07:00:00Z | World Cup 2026 Group D guide - fixtures, schedule, standings and odds for USA, Paraguay, Australia and Turkey - Sky Spor... | https://news.google.com/rss/articles/CBMi7wFBVV95cUxOR3h4dS1yN203SUx6dFlWTTZENXdNeVJRU3F2VHFJR0ROLXRBMzYwSU5mT2Vka204MUc2NzFzZDdXUVVaMTJzNGRKSktEUDlGYmZiblVCWXF3eElvbWVneTRhTkpLUlhNOXZyVENJZC1vRjNZSG5TdXlUUUl2MmctdlBnWnpZUFJXeWJETmdYOFA0SWowb3Fydl9WVk1NX0daSmJPS3YxQUVSeHhuLUdCWjdzdTBGa1ROa0JhWFVXWjM2d3FhNXdNdUU2YzF5RTgybE54SGl6d1IyZDVWekdkeGhxUS1CNFBZZzYtRzI5Zw?oc=5 |
| news | Squawka | market_data_or_odds | 2026-07-01T18:34:34Z | World Cup 2026 winner odds: Latest outright odds after Germany's round of 32 exit - Squawka | https://news.google.com/rss/articles/CBMihgFBVV95cUxPb0oxbGg2ZkN2NDQ1VGtpbi15a3pyTWN2emFlQTltaUhyQU1BSk9iWDZUVmczZXNYV3EtaXNyT3FkcU9BMktDNDI0ZVlGelVnc3NBNGlGNjRTNW1vQ2d0VGliWGc3cFNKa3VIMjd3Y2VOYktIQmdJUnQybkZIRXJ1M3piZGpFZw?oc=5 |
| news | Racing Post | market_data_or_odds | 2026-07-02T17:00:00Z | Paraguay vs France prediction: 11-2 Bet Builder tip, odds, team news \| World Cup 2026 - Racing Post | https://news.google.com/rss/articles/CBMi8AFBVV95cUxNdVZiUDRHR3A0X2Vxa1lTY2FKaUY3cERBQ255MWcyamt3eFdGUXgzbnFjWWdNTXQ4U0tmUXpIMXAxeUd6TWZpUFAtQlVBOXF3OXN4eVktZXQ4ZmtTamZoSk1xVjdRZ2JSbnNBUWcwZ1BSTlBJZDVES1BpbHhqdlhLRUhFQ1U3cExDTGg5OFlXcEhjODc2eWx2VWNRcWtPbm9JLWVTWVJwMmxIbnBEOG5lRlgtMVI3V3lVbjI0LUNkRi1teTE1ZHVmQjJCaE9JaTlMVjFPcVo5U25HV3dpb25JVTM3bTZsdlJpaVZMVk4zSFI?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0040`
- Confidence: `0.7000`
- Edge: `0.0025`
- Reasoning: Paraguay appear to still be alive after a major upset over Germany and are scheduled to face France in the Round of 16. That makes YES worth more than a near-zero eliminated-team price, but they remain a very long shot because France are favored and Paraguay would still need multiple knockout wins. The estimated edge versus the 0.15% YES price is only about 0.25 percentage points, far below the required conservative trading threshold. NO is also not attractive because the market NO price is already 99.85%, above the estimated fair NO probability of about 99.6%. Capital preservation favors no trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.004,
  "market_probability": 0.0015,
  "edge": 0.0025,
  "confidence": 0.7,
  "reasoning": "Paraguay appear to still be alive after a major upset over Germany and are scheduled to face France in the Round of 16. That makes YES worth more than a near-zero eliminated-team price, but they remain a very long shot because France are favored and Paraguay would still need multiple knockout wins. The estimated edge versus the 0.15% YES price is only about 0.25 percentage points, far below the required conservative trading threshold. NO is also not attractive because the market NO price is already 99.85%, above the estimated fair NO probability of about 99.6%. Capital preservation favors no trade.",
  "timeline_summary": "Post-event evidence from ESPN and related reports says Paraguay shocked Germany in the Round of 32. Newer Reuters/Robinhood/Racing Post items indicate Paraguay vs France is the upcoming Round of 16 match, so the market has not resolved and Paraguay remain alive but face a major favorite.",
  "source_quality": "mixed",
  "confidence_cap_reason": "No official bracket/odds source with full outright pricing was provided; several supporting items are aggregators or betting previews, and future knockout probabilities are inherently uncertain.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "PREVIEW Soccer-France wary of Paraguay revenge mission amid World Cup hype - Reuters",
      "url": "https://news.google.com/rss/articles/CBMiqgFBVV95cUxNYXMxUTZkWkQwQjYyZThQUXQ3VEQwZ2hpTEQ0ejFPRl9EVlRla1lYbXdRWUtxTDBwYXZrbXNWZzRrQ0RVVFp2TXNQQWlWMUFHd0tmMTQ3MU5oMGNyZzlUUVNLZ3hCRGk4c2gtRGZWcDE0eXhyaFlILVVvcG1rUlNaNENMZUhscHVXX1M5bHRldEVaQXUtRmxRN3ZBSVlfTEdpb3g2ZEphQ1lqQQ?oc=5",
      "summary": "Major-wire preview indicates Paraguay are set to play France, confirming they are still alive but facing an elite opponent."
    },
    {
      "source": "news",
      "title": "FIFA World Cup 2026 MD19 recap: Paragu...
```

## 6. Will Egypt win the 2026 FIFA World Cup?

- Top market ID: `558968`
- Condition ID: `0x7412d284c8f63791fec807f9b1f61c6fe61163621775a3dc8686cd2575272abe`
- YES/NO price: `0.0015` / `0.9985`
- Duration: `73174 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/25a538b4-a54d-4339-9c8e-1ef8aa175294.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558968`
- Selected condition: `0x7412d284c8f63791fec807f9b1f61c6fe61163621775a3dc8686cd2575272abe`
- Selected question: Will Egypt win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Egypt, 2026 FIFA World Cup, FIFA World Cup winner, Egypt national football team, 2026 World Cup`
- Queries:
  - Egypt 2026 FIFA World Cup odds
  - Egypt to win 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup winner odds Egypt
  - Egypt national football team 2026 World Cup qualification
  - Will Egypt win the 2026 FIFA World Cup

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Egypt 2026 FIFA World Cup odds | 10 | 72 | news:ok(25), reddit:ok(5), truth_social:ok(25), x:ok(20) |
| Egypt to win 2026 FIFA World Cup prediction market | 10 | 45 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(6) |
| 2026 FIFA World Cup winner odds Egypt | 10 | 48 | news:ok(15), reddit:ok(2), truth_social:ok(25), x:ok(8) |
| Egypt national football team 2026 World Cup qualification | 10 | 72 | news:ok(16), reddit:ok(17), truth_social:ok(25), x:ok(17) |

### Evidence Quality
- Results: `40` total, `40` dated, `36` fresh within 7d, `36` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2025-10-08T18:17:00+00:00` to `2026-07-03T00:16:00+00:00`
- Best source tier: `official`
- Source tiers: `official=1, subject_specialist=2, market_data_or_odds=17, aggregator=13, social=6, unknown_or_secondary=1`
- Top publishers: `x.com=10, CBS Sports=2, Covers.com=2, Gambling News=2, Goal.com=2, Squawka=2, TNT Sports=2, rg.org=2`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | Sky Sports | subject_specialist | 2026-06-27T07:00:00Z | World Cup 2026 Group G guide - fixtures, schedule, standings and odds for Belgium, Egypt, Iran and New Zealand - Sky Spo... | https://news.google.com/rss/articles/CBMi8AFBVV95cUxPN01MZGdfOVoxcTczLXFLQVpXU3BFRWt0dl9pRjR1ZmRJU1doeUszU3pUOGs4TGh0SDRaRXJKLThWdi1xNEdZSGVOTERIdW8zV0tFSDJxbmJ6Uk5tZnFXZjZhYmdaN1NadXBqRDJ6azdhTDdGWnB0cE1mQXk4UkpPZWItOWtoaVhaV0xFMEJqcXVnMmJJNkdVXzcwYWNZRXdRbDh2U1ZkMHF6aGZYaEpZYXBXNVBWY2ljZWVNdWtpcWk0RkdFNXBfYU1XYUFhTXo0UWMxOU0wWFVJR1VxaUxPZDZpNXRrdmluZEdQWEVjNzA?oc=5 |
| news | ESPN | subject_specialist | 2026-06-26T09:21:00Z | Egypt vs. Iran at World Cup 2026: TV channel, how to watch, kick-off time, live stream, referee, predicted line-ups - ES... | https://news.google.com/rss/articles/CBMi3wFBVV95cUxPRF9ib2ZKeVphTVphTnh6NUJaZXFrOXd5NVRuN3Z6cmdockJlZlhkeWtEMGlZS1d1S2loekl6RWRmdDB4eVhWRTRSLXJxTHV0c2tlSHNsRm9tMUlIU2NMdUFLb0lvZENhcDRBeDNrQUwzVjh6VEU3Z21uOGpnbkVIWVBoME9EQUtfNG8tRG9ON1ZtcjFXcmdtOUdNU0RNRHlYN0RXVzc1YzNqQ2VCOHdYRFJHUERJcUFYNm5tX2hLVXJiaXBxb1FlQXlXRGhVblVVaTFtOXBJcWFpckYxVzBz?oc=5 |
| x | x.com | market_data_or_odds | 2026-07-02T09:53:00Z | ⚽️ Football International 🇦🇺 – FIFA World Cup 2026 Australia 🆚 Egypt 📅 2026-07-03 \| ⏰ 19:00  Tip: BTTS No Odds: 1.66 | https://x.com/bet9jatruetips/status/2072619584193183861 |
| news | CBS Sports | market_data_or_odds | 2026-07-02T16:07:47Z | Australia vs. Egypt odds, prediction, time: 2026 World Cup Round of 32 picks from expert on 25-15 run - CBS Sports | https://news.google.com/rss/articles/CBMiqAFBVV95cUxOdEh4alNyUTBIMWtaX1VuUlZRdzlkbWV2eVRkOXJjM0QtWnNMRllXaUt1Ynp3eW1IUVBmWFBvSlFQNk12dXJOYlRLSmVtaGRWVFZiZ3lkTzZ0S28wUTZvMHJMZTVfTldaZDNhVXdxeFY5X25CUXczU1dWYmJvc2U4RlQ2ZWxNZ3RNY2FuTW9VaTVLLWVtOVU5UnJwZWRQblNZQU8teEdlU0o?oc=5 |
| news | SportsLine | market_data_or_odds | 2026-07-02T15:41:14Z | Australia vs. Egypt odds, predictions: 2026 World Cup Round of 32 picks from proven soccer expert - SportsLine | https://news.google.com/rss/articles/CBMiywFBVV95cUxPMXc5X0ctWXo3RGE1MVRObTUyWUVySkJCRzZnSS1SWFYxeHlDSGM1dk5zd2E5LXU1cDVja1RZcUp3UTc4ZnV5WlNha2dneC10dEJXTHBuNm9ZalZVSTVVelAyOHE0YWdlY3F4VDhOM3V3NHVNaUdlWGhvUDFIS1hmU1EyNVpIdG41Y1o1SzBWRkxKSVE3SnhJYkk0bjQ4akx3TkdaZHUzc1hycDMzTkc0dFo2REVxMVhZZEN5Q3FWZUl3Ynk2bUYzYUt5OA?oc=5 |
| news | TNT Sports | market_data_or_odds | 2026-07-02T15:14:06Z | Australia vs Egypt prediction tips and odds \| World Cup 2026 - TNT Sports | https://news.google.com/rss/articles/CBMiogFBVV95cUxPZ2pRT0lsSEtHVmVpeGtNT2VaNFpOOFJHSmRIaFM4S1huVlluam1UeGdYd1BUSzRsRU1fRko5RUNRMmgtcWQ0cEg4dmw4VDA3QWF0NjFMX0c1MnBzTnRLVFY1a0dsMW5hWUdfbktGaUxNUzFGcWhLWVJBWGRhQVgzakF6LVY1OVdhalVLTnNqU2EyaGxvYUZPRFBONXNsWGg2M2c?oc=5 |
| news | CBS Sports | market_data_or_odds | 2026-07-02T16:07:47Z | Australia vs. Egypt odds, prediction, time: 2026 World Cup Round of 32 picks from expert on 25-15 run - CBS Sports | https://news.google.com/rss/articles/CBMiqAFBVV95cUxOdEh4alNyUTBIMWtaX1VuUlZRdzlkbWV2eVRkOXJjM0QtWnNMRllXaUt1Ynp3eW1IUVBmWFBvSlFQNk12dXJOYlRLSmVtaGRWVFZiZ3lkTzZ0S28wUTZvMHJMZTVfTldaZDNhVXdxeFY5X25CUXczU1dWYmJvc2U4RlQ2ZWxNZ3RNY2FuTW9VaTVLLWVtOVU5UnJwZWRQblNZQU8teEdlU0o?oc=5 |
| news | TNT Sports | market_data_or_odds | 2026-07-02T15:14:06Z | Australia vs Egypt prediction tips and odds \| World Cup 2026 - TNT Sports | https://news.google.com/rss/articles/CBMiogFBVV95cUxPZ2pRT0lsSEtHVmVpeGtNT2VaNFpOOFJHSmRIaFM4S1huVlluam1UeGdYd1BUSzRsRU1fRko5RUNRMmgtcWQ0cEg4dmw4VDA3QWF0NjFMX0c1MnBzTnRLVFY1a0dsMW5hWUdfbktGaUxNUzFGcWhLWVJBWGRhQVgzakF6LVY1OVdhalVLTnNqU2EyaGxvYUZPRFBONXNsWGg2M2c?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0040`
- Confidence: `0.5800`
- Edge: `0.0025`
- Reasoning: Egypt appears to still be alive and scheduled for a Round of 32 match against Australia, which raises the probability above a pure pre-tournament longshot. However, winning the World Cup would still require five knockout wins, likely including matches against much stronger teams. The estimated edge versus the YES price is tiny and far below the conservative trading threshold; the NO price is also too close to fair value to buy. With mostly betting previews and aggregators rather than official or high-quality bracket/odds data, capital preservation favors no trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.004,
  "market_probability": 0.0015,
  "edge": 0.0025,
  "confidence": 0.58,
  "reasoning": "Egypt appears to still be alive and scheduled for a Round of 32 match against Australia, which raises the probability above a pure pre-tournament longshot. However, winning the World Cup would still require five knockout wins, likely including matches against much stronger teams. The estimated edge versus the YES price is tiny and far below the conservative trading threshold; the NO price is also too close to fair value to buy. With mostly betting previews and aggregators rather than official or high-quality bracket/odds data, capital preservation favors no trade.",
  "timeline_summary": "Newest relevant evidence from July 2-3, 2026 is pre-event coverage of Australia vs Egypt in the World Cup Round of 32, indicating Egypt advanced from the group stage and has not yet been eliminated. There is no post-event evidence showing Egypt has advanced beyond the Round of 32 or become a credible title contender.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Evidence is mostly market/odds articles and aggregators; no official bracket source or decisive post-event result beyond Egypt being in the Round of 32.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Australia vs. Egypt World Cup odds, picks and predictions - Sportsbook Wire",
      "url": "https://news.google.com/rss/articles/CBMi0AFBVV95cUxNNElEd0p2YVUyeEtUaVFUd0pzTk56UGQtMjQtV0VDZ1AyX0JRTTllbE5yWU1kS21EYjI5bmFfZHFSdmt2aF9FRlktZTBuNkFHMC02VWQ5M1c5MkVaNnVQQnpsWTNTdTI5SVN5aDVKM09XT2I1M3VkUlVGRlkyczlSdWY3UnJVSUpXQ3VUMzNTWjg4QVE4QnV1RzJFQlRIQWdHRUVHTDBMM1VQSW9fV2RKQjJVT1pPaVo0dU9OLXFRQ1hlNFZ2akZhalRYRUpHak5p?oc=5",
      "summary": "Current betting preview for Australia vs Egypt in the World Cup knockout stage, supporting that Egypt is still alive."
    },
    {
      "source": "news",
      "title": "Opening odds for Australia vs. Egypt in the 2026 ...
```

## 7. Will Belgium win the 2026 FIFA World Cup?

- Top market ID: `558946`
- Condition ID: `0x32cfa52198e85e070d1b17d1b53c5c3a6aaae7736cdc33fa6aa04d353f0c2811`
- YES/NO price: `0.0125` / `0.9875`
- Duration: `91092 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/9d26818c-879f-4074-afcb-e9f3fa9d1057.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558946`
- Selected condition: `0x32cfa52198e85e070d1b17d1b53c5c3a6aaae7736cdc33fa6aa04d353f0c2811`
- Selected question: Will Belgium win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Belgium, 2026 FIFA World Cup, World Cup winner, Belgium national football team, 2026`
- Queries:
  - Belgium win 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup winner Belgium odds
  - Belgium national team 2026 World Cup outright odds
  - FIFA World Cup 2026 winner prediction market Belgium

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Belgium win 2026 FIFA World Cup prediction market | 10 | 46 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(7) |
| 2026 FIFA World Cup winner Belgium odds | 10 | 50 | news:ok(15), reddit:ok(1), truth_social:ok(25), x:ok(10) |
| Belgium national team 2026 World Cup outright odds | 10 | 40 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(1) |
| FIFA World Cup 2026 winner prediction market Belgium | 10 | 39 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:timed_out(0) |

### Evidence Quality
- Results: `40` total, `40` dated, `38` fresh within 7d, `40` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-06-11T17:35:00+00:00` to `2026-07-02T22:36:00+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=2, market_data_or_odds=20, aggregator=15, social=3`
- Top publishers: `Squawka=5, x.com=5, USA Today=4, Yahoo Sports=4, FOX Sports=3, New York Post=3, Robinhood=3, talkSPORT=3`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-07-02T21:01:30Z | 2026 FIFA Men's World Cup: How Belgium made the Round of 32 - The New York Times | https://news.google.com/rss/articles/CBMiuAFBVV95cUxQdFhPRDBRMVBkUUF2dl9CUWoxY2padTljcm1MMzE3V3c0S1JQTjV5bmZIdTMtamFnS1NwWWp6YlF5Wi10VUlTSm1KVDZDZEhLd29zR0tmUTJ6Qm9aLVI1R21JOERlLTNXalRHSFBoTTl2OWdtazBSVjlFTzAwSDFyMWx3d2loel9Sa0hacmhHY2M1NWtvRDFGU2tqWk5LQkZMdUlYUXNjMUJFQ2UwSEJ5c29rbm5pU0hI?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-02T17:59:00Z | United States vs. Belgium 2026 World Cup odds: Americans in a toss-up to make quarterfinals - The New York Times | https://news.google.com/rss/articles/CBMikwFBVV95cUxPQkoyVnFtRzhFRXh5Y19SR1JQbTd0d2ZOM3BDYm9iQjBKbng5eVIzdzFCN3g5UGZrdExIdXhHckY5aUhFR3pHdWRfMThIVThfX2hGNnNzaWV4U2lqQy1BMk1BTHozYklNNS1sSnlDdi1zd05ReXVCaGx3OXpqZjJaamZnMmZvQnlYWWdQckJQNGFVR1E?oc=5 |
| x | x.com | market_data_or_odds | 2026-06-30T22:39:00Z | here are the current odds for the 2026 fifa world cup winner on polymarket. the prices represent the probability (e.g., | https://x.com/bankrbot/status/2072087593903374638 |
| news | The Big Lead | market_data_or_odds | 2026-07-02T17:48:26Z | Updated 2026 FIFA World Cup championship odds ahead of USA-Belgium - The Big Lead | https://news.google.com/rss/articles/CBMiaEFVX3lxTE9nQ1NsQ1dzcm9DMDVueUhPWXlFM2RvZzR2czBxVXlGbWF4X2RCcVRnakFpYlhOZk1DVjkzNUIyQy1DUTlEZTIzZU9TX0JKdjI5MVVJWmdUWHk1cVgxTUZqbXpmRVVWNUU3?oc=5 |
| news | Squawka | market_data_or_odds | 2026-07-02T09:06:56Z | Belgium to win World Cup 2026 odds: Outright odds, top goalscorer & odds to win group - Squawka | https://news.google.com/rss/articles/CBMihgFBVV95cUxNODcxZHgxeTF4RHd1ZXlYSmhhWHJXTVlmc25XYU1kRzFjMTdodEdrLVJyajl5RmZ0UVNHbV9yUU5ZMlRwTHRXYmUtUlBXRkJzVzZHMllvX3ZZZ3R5MVZGOTFYR3BKcGIyeldkVHlUUW5oSHdiakd1OHNjeTdlWEhGeklCZmhGZw?oc=5 |
| news | FOX Sports | market_data_or_odds | 2026-07-02T22:36:00Z | 2026 World Cup Odds: USA Opens As Slight Favorites vs. Belgium In Round Of 16 - FOX Sports | https://news.google.com/rss/articles/CBMijgFBVV95cUxNbmZYU0p3SW5lYTZSQWprbk4zaEFna25hanBPSDd1aDI5bTIzbEtfRFlBYkZqT1FVMXN5Y29JSGNpVV8tR2FoU3k2RGRITXJweUhpMmZxdTdUVmYxLVdveFRyZHFnX3dHbGpjZGlYQm5nWmE1d1JHZU5UZGM1R3RENldmTTl2cTJGZWRPRi130gGOAUFVX3lxTFBlaXB3NUxaR2NJR0phWklXTVd4dVVXSjlKNTdXYVg5YUxJcjlyZFFMU0VvdmNlaDVidnRKRHJCb0hXRXpRc29oek1WU185VW00b256R1VPQjJJYldETG1tbjN0eVZhamxYYm1xZFA3TTRqYnkwNXFjZTVndzljVGE2U1ZUekNHZXN0c2IweHc?oc=5 |
| news | Yahoo Sports | market_data_or_odds | 2026-07-02T17:06:35Z | World Cup 2026, odds: USMNT opens as small favorite vs. Belgium in Round of 16 - Yahoo Sports | https://news.google.com/rss/articles/CBMi1AFBVV95cUxPV3Y5c1ZJVFlfMGM3VG1tVU5EQlAzTGxvMmNCWGRCSnB5QklsSEVXbEQ2NXNIby1rdmlBVTVUcl95bDdQNGxHTThJVE1xX2U0Wmo5S3UtREVpOEZoelhILWdfLXV5MGlkR0ZqTTEzdXR1eXZNdVZFa25uM1FncXlhZVdWLWtHZS1odlA2U3VEbVE2cTZ2R1lWZnpqY3BjRnZpejhoV00xRThhYjgyZkxtZFFtRUViU2R0R3B4aXNmZkhhd3pzSXg4U3RmdDNrWVF4WWxFaw?oc=5 |
| news | FOX Sports | market_data_or_odds | 2026-07-02T22:36:00Z | 2026 World Cup Odds: USA Opens As Slight Favorites vs. Belgium In Round Of 16 - FOX Sports | https://news.google.com/rss/articles/CBMijgFBVV95cUxNbmZYU0p3SW5lYTZSQWprbk4zaEFna25hanBPSDd1aDI5bTIzbEtfRFlBYkZqT1FVMXN5Y29JSGNpVV8tR2FoU3k2RGRITXJweUhpMmZxdTdUVmYxLVdveFRyZHFnX3dHbGpjZGlYQm5nWmE1d1JHZU5UZGM1R3RENldmTTl2cTJGZWRPRi130gGOAUFVX3lxTFBlaXB3NUxaR2NJR0phWklXTVd4dVVXSjlKNTdXYVg5YUxJcjlyZFFMU0VvdmNlaDVidnRKRHJCb0hXRXpRc29oek1WU185VW00b256R1VPQjJJYldETG1tbjN0eVZhamxYYm1xZFA3TTRqYnkwNXFjZTVndzljVGE2U1ZUekNHZXN0c2IweHc?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0150`
- Confidence: `0.5800`
- Edge: `0.0025`
- Reasoning: Belgium is still alive, having reached the knockout rounds, but the most recent evidence frames their next match against the United States as roughly a toss-up or with the USA slightly favored. Outright title odds remain very low and Belgium is not described as a leading contender compared with teams like France or Spain. The market YES price of 1.25% is close to a reasonable estimate around 1.5%, leaving only a tiny edge, far below the required conservative trading threshold. Capital preservation favors no trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.015,
  "market_probability": 0.0125,
  "edge": 0.0025,
  "confidence": 0.58,
  "reasoning": "Belgium is still alive, having reached the knockout rounds, but the most recent evidence frames their next match against the United States as roughly a toss-up or with the USA slightly favored. Outright title odds remain very low and Belgium is not described as a leading contender compared with teams like France or Spain. The market YES price of 1.25% is close to a reasonable estimate around 1.5%, leaving only a tiny edge, far below the required conservative trading threshold. Capital preservation favors no trade.",
  "timeline_summary": "Post-event evidence indicates Belgium advanced past Senegal into the Round of 16. Newer pre-match odds for USA vs. Belgium describe the Round of 16 as a toss-up or slight USA edge, so Belgium remains alive but faces immediate elimination risk. No decisive post-event evidence supports Belgium being likely to win the tournament.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Outright probability is inferred mostly from odds/aggregator coverage and current knockout positioning; no official or decisive source establishes a large mispricing.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "2026 FIFA Men's World Cup: How Belgium made the Round of 32 - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMiuAFBVV95cUxQdFhPRDBRMVBkUUF2dl9CUWoxY2padTljcm1MMzE3V3c0S1JQTjV5bmZIdTMtamFnS1NwWWp6YlF5Wi10VUlTSm1KVDZDZEhLd29zR0tmUTJ6Qm9aLVI1R21JOERlLTNXalRHSFBoTTl2OWdtazBSVjlFTzAwSDFyMWx3d2loel9Sa0hacmhHY2M1NWtvRDFGU2tqWk5LQkZMdUlYUXNjMUJFQ2UwSEJ5c29rbm5pU0hI?oc=5",
      "summary": "Major-source evidence that Belgium reached the knockout stage, keeping the YES outcome alive."
    },
    {
      "source": "news",
      "title": "Belgium advances to World Cup Round of 16 after comeback win over Senegal - Crypto Briefing",
      "url": "https://news.google...
```

## 8. Will Cape Verde win the 2026 FIFA World Cup?

- Top market ID: `558970`
- Condition ID: `0x3bc69cb672591e4fcd2ef856b64b219a906e15d4601b50066ac81a446574dfaf`
- YES/NO price: `0.0005` / `0.9995`
- Duration: `73560 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/194795a3-5ad2-456b-b372-ef306b67ce6d.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558970`
- Selected condition: `0x3bc69cb672591e4fcd2ef856b64b219a906e15d4601b50066ac81a446574dfaf`
- Selected question: Will Cape Verde win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Cape Verde, 2026 FIFA World Cup, FIFA World Cup 2026 winner, Cape Verde national football team, World Cup qualification`
- Queries:
  - Cape Verde 2026 FIFA World Cup odds
  - Cape Verde win 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup winner odds Cape Verde
  - Cape Verde national football team World Cup 2026 qualification
  - FIFA World Cup 2026 outright winner betting odds

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Cape Verde 2026 FIFA World Cup odds | 10 | 60 | news:ok(15), reddit:ok(2), truth_social:ok(25), x:ok(19) |
| Cape Verde win 2026 FIFA World Cup prediction market | 10 | 46 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(7) |
| 2026 FIFA World Cup winner odds Cape Verde | 10 | 48 | news:ok(15), reddit:ok(1), truth_social:ok(25), x:ok(8) |
| Cape Verde national football team World Cup 2026 qualification | 10 | 64 | news:ok(25), reddit:ok(2), truth_social:ok(25), x:ok(13) |

### Evidence Quality
- Results: `40` total, `40` dated, `37` fresh within 7d, `38` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2025-09-04T21:03:00+00:00` to `2026-07-03T02:02:00+00:00`
- Best source tier: `official`
- Source tiers: `official=2, wire_or_major=2, subject_specialist=1, market_data_or_odds=11, aggregator=15, social=9`
- Top publishers: `x.com=11, Yahoo Sports=3, OregonLive.com=2, SportsLine=2, Al Jazeera=1, Bergen Record=1, Bleacher Report=1, Diario AS=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| x | x.com | official | 2026-06-25T06:07:00Z | Can Cape Verde advance to the next round?  I just placed my first bet on FIFA World Cup 2026 at @OmenX_Official.  If Cap | https://x.com/liebe19_/status/2070026176136134971 |
| news | UEFA.com | official | 2026-07-02T23:29:22Z | Spain at the World Cup 2026: Squad, fixtures, group and history - UEFA.com | https://news.google.com/rss/articles/CBMi3AFBVV95cUxPMjVWVklXRC1XaWRZSlQ3X2s0RDk1UTliTVFKbjNzX2NRUmN0YVlYeERCS3B3ckROTXNMWVI4WFFNN2F0WVBQN0ZTekpJU292empibjJ4Y2FnODhFWm9SYU5VR1RZVlFzRGIxcklUODNpRVRxeDVrSXBlWFpmcTJJT29uTW9teDZ6VmQ0a3o4ZTVrcVZJUVZJYVZ0ajN1MGNfeXdJU09rbFNic3p1ckQyQnR6eDhHbTQwS3E2a29JcS1Hd2dvOUJLTDdvTjhCZnh5VDNaNVk1MEoyTkg2?oc=5 |
| news | Al Jazeera | wire_or_major | 2026-07-01T15:55:30Z | Cape Verde: All to know before FIFA World Cup knockout against Argentina - Al Jazeera | https://news.google.com/rss/articles/CBMirwFBVV95cUxPeWJFLWMwSXBfNzJ2NzFzWVFQMmFSS3NKdlZqUUE4XzM0eEFEa0xjcFRDMlR0QmpCaFNQc2VmZ1paakY1eDNYaWJiTThiWjJpMWpmSTBINUNLNVNTbGQyN3Q5Tnd0anFSek56TW9oNHVVa3BIcnJRR0htNUFJNDNsR0IxRV93UFFGNEJqNTRqTUJNZ2R6ZFNqSjQ3c0RxaUxmSVJ2ZWU3Y1VtZzRoWHhV0gG0AUFVX3lxTE15eTQxamM4Mk9PTHdrMXlSTDFmeEYxQVpBbmYwdjBZV3F6bTRGN2ZweTN3TU4wdlVIZlF6T1JqU2x5X05fdlJvMHEzWnQycm5wUXlQMjljc01FX0ZBS0I2VzZ5Sks4cXFzekJKRzZubHA5ZFNhaFQ5ckVNdVZ3UHV0cHM5TmhIWFBwczRTMkt3bkJsMXFWQnFfZThEYXAwZ2ROVkNpNHNDdjZXcDlqT0ZRWUpCZA?oc=5 |
| news | The New York Times | wire_or_major | 2026-06-27T23:05:42Z | Cape Verde are smallest nation to reach World Cup knockouts, is Messi’s path to final opening up? - The Athletic - The N... | https://news.google.com/rss/articles/CBMikwFBVV95cUxQQmNULWxlQTlxbFJZTXFRX21EYWNLdGVwa1B1M2dxeUkyVmF6Sll1VnBSUDRzY3ZsY0JOZ0RSaS1ZeTk5Tlg5aXY3Wm9fUFZuRThkOTRoRUp6aTVkNmxvclFNaTRpSUdHU3JkM0dNbHZWTm94RmJTZDZSQmlxTFdZYVFBNUJiMmx4S2VLclNnUzJoVUE?oc=5 |
| news | Sky Sports | subject_specialist | 2026-07-03T01:01:44Z | World Cup 2026 bracket and knockout fixtures - who's facing who in the last 32 and route to final - Sky Sports | https://news.google.com/rss/articles/CBMi4wFBVV95cUxQT19ocmJUWUVZaUEzcVViay1mMlJvdEd5R0hCaFdEVG5NRzFNQUE0VkhhQXJRNjJCZXZiTmVGZUM0ZUFuYVV5RFMyOTExM2xYeC03YXRqTzhQajhWcWlCTHdKMnpRSFFMbUpBN1NvUGlfdDJGLU5KV1F1Ql9JWUgyR0xSZS10VGdxalNhaXUxQXliYk1FWmV5Tm1qdy1VRDZTWDYwSjhVM05PS1NOWUJmbDZiZFQ3bmlNdENuV04yV0JFVzdDaUVnWDdVcERtU05VUlNoVFJlRFNVejJxUVFMOEx5WQ?oc=5 |
| news | TNT Sports | market_data_or_odds | 2026-07-02T21:36:57Z | Argentina vs Cape Verde prediction, tips and odds \| World Cup 2026 - TNT Sports | https://news.google.com/rss/articles/CBMiqAFBVV95cUxOblJjVkRIUE55R0tFWkZwb0FwU0dNOENNZmNRRVNOZmRUR2hoTWRBYTFpbXpiMzlMZEcyNGFEclpVdjdtajBHMHo2ZlVTU2VhTXBjWjBIMjRPRV9uQzQ5OXVtVnFJVk9kQ1JzNVR2dmZBMHV3VVA5U1JabEpZTlpLNUhRcHdXZDJqRURCRlV6NWFjZFpkaVRtX2tKZ1FsRTZIUmJlZmR4YUI?oc=5 |
| news | SportsLine | market_data_or_odds | 2026-07-02T14:56:45Z | Argentina vs. Cape Verde odds, lines, predictions: 2026 World Cup Round of 32 picks from proven soccer expert - SportsLi... | https://news.google.com/rss/articles/CBMi2gFBVV95cUxNM3plVHlzblhDd3NFZElHMVlaOHBvcW9wN3NtNnlydWFTczdSczJQY2R5TWJYSmhwXzdmeHdZUDhSelIyS1hETnprZkxhZkR5dzNZbXpxcmsxTHRYeW4yUXFlSDN4cUh0NW15Snh4Y09pQXVlQUxFQTRNU1I2eWh3S0prU0dVcFQzMkRXaXhndHdPd2FWS2dlVGRLZ0pMUnZTbWowTUtZcUlYckZWUUtvMlZTRkx0OXJ3UndKVjkzV3paWEZTMUd3b3l0SXhFVHFWNWw0SmthcVMxdw?oc=5 |
| news | Bleacher Report | market_data_or_odds | 2026-07-02T11:19:04Z | Messi, Argentina vs. Cape Verde Top Storylines, Odds, Live Stream for World Cup 2026 - Bleacher Report | https://news.google.com/rss/articles/CBMivgFBVV95cUxOaEtBcmNud2YyRi1JcWFUdHd2X2dFNXlfdjRXRFJnMTZGLW5SMnpDbk5DVXRqSkoweDN3R1B5QXhwdnU3OE1SRUZ3aE5vcmw2bnhveGxjT3laT2czRm41eHg5WndfTFVKUFVJa2pMUWNCRlBFUjBReUUwdUxyaXhjQjlCSDZvZ1FLeVJkN3VOUlZOLTRqTzFlZWZDODhON0VyN1A0OTF3UHVyOTFpVlh6NG5Pc1Rud2Y2cHpzRmhR?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0005`
- Confidence: `0.5800`
- Edge: `0.0000`
- Reasoning: Cape Verde appear to still be alive in the tournament and are scheduled for a Round of 32 knockout match against Argentina, but the evidence only establishes survival to the knockouts, not a materially higher chance of winning the entire World Cup. At a YES price of 0.0005, the market already implies an extremely small title probability. Buying NO offers essentially no conservative edge because NO is priced at 0.9995, leaving negligible upside and no 8-point edge. Buying YES is not justified because Cape Verde would need multiple major upsets, starting against Argentina. Capital preservation favors no trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.0005,
  "market_probability": 0.0005,
  "edge": 0.0,
  "confidence": 0.58,
  "reasoning": "Cape Verde appear to still be alive in the tournament and are scheduled for a Round of 32 knockout match against Argentina, but the evidence only establishes survival to the knockouts, not a materially higher chance of winning the entire World Cup. At a YES price of 0.0005, the market already implies an extremely small title probability. Buying NO offers essentially no conservative edge because NO is priced at 0.9995, leaving negligible upside and no 8-point edge. Buying YES is not justified because Cape Verde would need multiple major upsets, starting against Argentina. Capital preservation favors no trade.",
  "timeline_summary": "Newest relevant evidence is pre-event: July 3 sources show Argentina vs Cape Verde is upcoming in the knockout bracket. Earlier major sources confirm Cape Verde reached the knockouts. No high-quality post-event evidence shows Cape Verde advanced further or was eliminated.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Most probability-relevant evidence is pre-event betting/preview content and aggregators; high-quality sources mainly confirm bracket status, not title odds.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Cape Verde: All to know before FIFA World Cup knockout against Argentina - Al Jazeera",
      "url": "https://news.google.com/rss/articles/CBMirwFBVV95cUxPeWJFLWMwSXBfNzJ2NzFzWVFQMmFSS3NKdlZqUUE4XzM0eEFEa0xjcFRDMlR0QmpCaFNQc2VmZ1paakY1eDNYaWJiTThiWjJpMWpmSTBINUNLNVNTbGQyN3Q5Tnd0anFSek56TW9oNHVVa3BIcnJRR0htNUFJNDNsR0IxRV93UFFGNEJqNTRqTUJNZ2R6ZFNqSjQ3c0RxaUxmSVJ2ZWU3Y1VtZzRoWHhV0gG0AUFVX3lxTE15eTQxamM4Mk9PTHdrMXlSTDFmeEYxQVpBbmYwdjBZV3F6bTRGN2ZweTN3TU4wdlVIZlF6T1JqU2x5X05fdlJvMHEzWnQycm5wUXlQMjljc01FX0ZBS0I2VzZ5Sks4cXFzekJKRzZubHA5ZFNhaFQ5ckVNdVZ3UHV0cHM5TmhIWFBwczRTMkt3bkJsMXFWQnFfZThEYXAwZ2ROVkNpNHNDdjZXcDlqT0ZRWUpCZA?oc=5",
      "summary": "Major-so...
```

## 9. Will Canada win the 2026 FIFA World Cup?

- Top market ID: `558952`
- Condition ID: `0x67443cb1ffb2bf180f7df5b6ca7adff63f7e8e933c7e41405ba118f3e9f8befb`
- YES/NO price: `0.0025` / `0.9975`
- Duration: `72671 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/abb94aad-70da-4300-8b5d-f70fbcc87e55.json`

### Market Selection
- Selected ID: `558952`
- Selected condition: `0x67443cb1ffb2bf180f7df5b6ca7adff63f7e8e933c7e41405ba118f3e9f8befb`
- Selected question: Will Canada win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Canada, 2026 FIFA World Cup, FIFA World Cup winner, Canada national soccer team, 2026 World Cup`
- Queries:
  - Canada 2026 FIFA World Cup odds
  - Will Canada win the 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup winner odds Canada
  - Canada national team 2026 World Cup chances
  - 2026 FIFA World Cup outright winner Canada

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Canada 2026 FIFA World Cup odds | 10 | 68 | news:ok(15), reddit:ok(12), truth_social:ok(25), x:ok(19) |
| Will Canada win the 2026 FIFA World Cup prediction market | 10 | 59 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(20) |
| Canada national team 2026 World Cup chances | 10 | 75 | news:ok(16), reddit:ok(17), truth_social:ok(25), x:ok(20) |

### Evidence Quality
- Results: `30` total, `30` dated, `28` fresh within 7d, `28` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-03-17T15:31:00+00:00` to `2026-07-02T23:19:22+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=2, subject_specialist=1, market_data_or_odds=13, aggregator=7, social=6, unknown_or_secondary=1`
- Top publishers: `x.com=8, AL.com=3, USA Today=3, Yahoo Sports=3, FOX Sports=2, 1X2 📉 Initially Odds:=1, 1X2 📉 Initially Odds: 1.7=1, Al Jazeera=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-07-02T23:19:22Z | 2026 FIFA Men's World Cup: How Canada made the Round of 32 - The Athletic - The New York Times | https://news.google.com/rss/articles/CBMitwFBVV95cUxNNVIxUEdid0NqMmdqeVEwR0pKc0xuVkdJVTJkYjRYX2o1TWFYNTYtUkIyX0w4aFREakFjSDIwSnRhVUhET2MzWl9sRERzWDk5Uzk2UkUzN3B6RTVGUlEzMU5RaUR3eG5aYjllVWF6Y0l3Uk5iR0Robkk3S1pEUklIMnFaSC1STVRXVkVHakQ5cy1PVmVYU1VPaHhaYWcwaDdUbXhkNU9KWDFlNUw4S2QzSjliNXB5WUE?oc=5 |
| news | Al Jazeera | wire_or_major | 2026-07-02T12:41:10Z | Portugal vs Croatia: FIFA World Cup – Ronaldo-Modric, prediction, team news - Al Jazeera | https://news.google.com/rss/articles/CBMivwFBVV95cUxQcWtqNTdLY3B4WUhVaHVpd3UzbnJiRG9uSmQ0MkFpZm9ObUlhMDllMTJWbjJheHhCZF9qbnJrSDMtQ19aSUlhRFBqYzBCV2QtMURvVC1JMTFiclZvS2FFVVVLWWxJRkNXZ01mNWotVE93aXQ1THRTbUstVi1uWlg2d0JzZkVYQWFKWmJxdlhXT2xXRy0zOFZxaE9VODA1SHBWdTZpU3JPNFJTbXhGNE5Pa204QXc4dWlLdVY5bThrY9IBxAFBVV95cUxOaUlIcVBxdnJfcjdQWk0zdV81blA5NXpseWVoamNHaFNtYWVlTnpVWE5SVWtObWp6UTg1cm9JaWlzYUpyUU4tM2xscU12Um9TZmx3U1E0b3JoSUFaNlJQSG4wcDAzcmJUdHZqeDdCZUhqRzhUSTVuZGxIdUV4US1BcVZLbXA0X2hCaUxtWEZYZXhyOE1INHlsdmJRSVdJbXMzU3lIdmdZZ2FUclBKMUlFV3F3TFQ2UVl0VHRxU1J3WEVDcHhV?oc=5 |
| news | ESPN | subject_specialist | 2026-07-02T15:17:00Z | World Cup: One big question for every round-of-16 team - ESPN | https://news.google.com/rss/articles/CBMiuwFBVV95cUxNQ2lCN0NkeHZvTDU3NVBzc3ZKeXMxN1djRXB0eWx2cjdoT3RyN1ZHQk1LOHI3dF9xblF0NDRIU2kzbmpQeGMzNVhrSWw0ZDlwVkI3dXRpaUtwNGtpejduN2xBZHhfUjlBTFh3VWlLWGZNOXFrZERwb195Rk0xY0g4TU9BTVByQUZWNWRueTlkSmNtRmxVSm01Z3paWlJtNU9FN3U0SmJhYmJZLVEta0RJU1ZyWXJaOWsxeFdr?oc=5 |
| news | DraftKings Network | market_data_or_odds | 2026-06-30T14:39:00Z | Opening odds for Canada vs. Morocco in the FIFA 2026 World Cup - DraftKings Network | https://news.google.com/rss/articles/CBMiqgFBVV95cUxNMENlWE8yODVCblNBdmFxUW5OMHVWeWdmY0xGOHQ1b3lsT290RWREaGFFZFFWNFpGeDl5ZTM0bk5PQTBSaHF3aWMxQXdheWRpRmtBRXZjelVnQUJWZzkwQVhCX1hSNmlpTlA4OUlncnUtRF9Tam1xVG90a1A3R01Pd1JWOGpiTFVDNVlGOWtSRFpGdDJhcHltWjRfYWR3VENvcGk2bHFTalJzQQ?oc=5 |
| x | 1X2 📉 Initially Odds: 1.7 | market_data_or_odds | 2026-06-30T09:30:00Z | 🏆 soccer - FIFA World Cup 🕒 Sat, 4 Jul 2026, 18:00 CET  Canada - Morocco 💡 Tip: 2 (1.79) - 1X2 📉 Initially Odds: 1.7 | https://x.com/Live2Sport_com/status/2071889146956722205 |
| x | x.com | market_data_or_odds | 2026-07-02T23:13:00Z | What are Mexico's odds of winning the FIFA world cup tournament? This from ChatGPT..... Mexico's odds of winning the 202 | https://x.com/vbboyd/status/2072820940031824270 |
| news | Yahoo Sports | market_data_or_odds | 2026-07-01T14:17:22Z | Who will win the World Cup 2026? Latest odds, favorites, predictions and FIFA rankings - Yahoo Sports | https://news.google.com/rss/articles/CBMif0FVX3lxTE1mZ0gwWDVYZ0VQQU1wbk03cG9ZRTR4SE9LZWpPak1CeEdRanh5RTZTUlp3YzZzY3RJQVBlSDRQMnA3VmRoR1MwWFllRzhiaWRZYUlYSngzQXNVT3JZb2FObGxTNmFlQ1dQdkUzQTJzbDlZVEhXR2RBX1VNd253dEk?oc=5 |
| x | 1X2 📉 Initially Odds: | market_data_or_odds | 2026-06-28T18:00:00Z | 🏆 soccer - FIFA World Cup 🕒 Mon, 29 Jun 2026, 21:30 CET  Germany - Paraguay 💡 Tip: 1 (1.33) - 1X2 📉 Initially Odds: | https://x.com/Live2Sport_com/status/2071292743117127798 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0035`
- Confidence: `0.6800`
- Edge: `0.0010`
- Reasoning: Canada appears still alive and has reached the knockout stage, so YES is not zero. However, the evidence only supports a very small outright title chance: Canada is not listed among favorites, faces Morocco next, and available betting-market evidence suggests Morocco is favored. The YES market price of 0.25% is close to a conservative estimate around 0.35%, producing only a tiny edge that is far below the required threshold for capital-preservation trading. NO is also not attractive because the NO price is already extremely high.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.0035,
  "market_probability": 0.0025,
  "edge": 0.001,
  "confidence": 0.68,
  "reasoning": "Canada appears still alive and has reached the knockout stage, so YES is not zero. However, the evidence only supports a very small outright title chance: Canada is not listed among favorites, faces Morocco next, and available betting-market evidence suggests Morocco is favored. The YES market price of 0.25% is close to a conservative estimate around 0.35%, producing only a tiny edge that is far below the required threshold for capital-preservation trading. NO is also not attractive because the NO price is already extremely high.",
  "timeline_summary": "Newest useful evidence from July 2 is pre-match/knockout-stage coverage: Canada has advanced and is scheduled to face Morocco on July 4. There is no decisive post-event evidence that Canada has won or been eliminated from the tournament.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Outright probability relies heavily on odds articles, aggregators, and pre-event previews rather than official bracket/result confirmation and full current futures odds.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "2026 FIFA Men's World Cup: How Canada made the Round of 32 - The Athletic - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMitwFBVV95cUxNNVIxUEdid0NqMmdqeVEwR0pKc0xuVkdJVTJkYjRYX2o1TWFYNTYtUkIyX0w4aFREakFjSDIwSnRhVUhET2MzWl9sRERzWDk5Uzk2UkUzN3B6RTVGUlEzMU5RaUR3eG5aYjllVWF6Y0l3Uk5iR0Robkk3S1pEUklIMnFaSC1STVRXVkVHakQ5cy1PVmVYU1VPaHhaYWcwaDdUbXhkNU9KWDFlNUw4S2QzSjliNXB5WUE?oc=5",
      "summary": "Major-source coverage indicates Canada reached the knockout stage, keeping a title path alive."
    },
    {
      "source": "news",
      "title": "World Cup: One big question for every round-of-16 team - ESPN",
      "url": "https://news.google.com/rss/articles/CBMiuwFBVV95cUxNQ2lCN0NkeHZvTDU3NVBzc3ZKeXMxN1djRXB0eWx2cjdoT3RyN1ZHQk...
```

## 10. Will Portugal win the 2026 FIFA World Cup?

- Top market ID: `558940`
- Condition ID: `0x4f3421fb2daf5cca7430ed8d8132463963081572d75434393a1808fdb8829fe8`
- YES/NO price: `0.0655` / `0.9345`
- Duration: `81488 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/78572c09-17a8-48e5-8c56-2becf25e3c97.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558940`
- Selected condition: `0x4f3421fb2daf5cca7430ed8d8132463963081572d75434393a1808fdb8829fe8`
- Selected question: Will Portugal win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Portugal, 2026 FIFA World Cup, World Cup winner, Portugal 2026, FIFA World Cup 2026`
- Queries:
  - Portugal win 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup winner Portugal odds
  - Portugal 2026 World Cup outright winner market
  - FIFA World Cup 2026 winner prediction market
  - Will Portugal win the 2026 FIFA World Cup

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Portugal win 2026 FIFA World Cup prediction market | 10 | 61 | news:ok(15), reddit:ok(4), truth_social:ok(25), x:ok(20) |
| Portugal 2026 World Cup outright winner market | 10 | 38 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:timed_out(0) |
| FIFA World Cup 2026 winner prediction market | 10 | 62 | news:ok(15), reddit:ok(6), truth_social:ok(25), x:ok(20) |

### Evidence Quality
- Results: `30` total, `30` dated, `29` fresh within 7d, `30` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-06-09T06:56:00+00:00` to `2026-07-03T01:09:00+00:00`
- Best source tier: `market_data_or_odds`
- Source tiers: `market_data_or_odds=22, aggregator=5, social=3`
- Top publishers: `x.com=11, Squawka=9, AL.com=1, ATS.io=1, Bettors Insider=1, Crypto Briefing=1, European Gaming=1, Goal.com=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | Bettors Insider | market_data_or_odds | 2026-07-02T16:29:18Z | France Prediction Market Odds to Win the 2026 World Cup: Kalshi and Polymarket Data Ahead of Spain vs Austria and Portug... | https://news.google.com/rss/articles/CBMikgJBVV95cUxOT19lNU5INHlLb213RUZ1cTJVX0RUd0RUOEJoNG5pWnBlY3FNUFBWNk1qeHNaSUkxUzZKUTY4RnhSdjBYVS01NS0wQkc4ZndkVUFrR01EWlgySHZ6cXFpSm5GS0J6OXVTLWl6OGFtLXFNVnNma0U2UUxaeWEyZ1ZTMGd5RjlveXc0UkJEVzdRYWhrNVhTN0kzQnNXZ3hwQ1V0WUxMOW9BSFNsQVR1ZjY3TGtiZ2JNZi1wclBHbWphcDcyMTdKTThKNjIyU3pGWjFrUnYzQWx6NXlnODFaeUFkRFpKY2RQeXp5LTFJSjVaVmRvb2JvTFVVT1RoV3lXUlNuZklPVFNNYkZ3aTNRRHpFeml3?oc=5 |
| x | x.com | market_data_or_odds | 2026-06-30T17:28:00Z | #Mexico vs #Ecuador #Kalshi Deep Dive Scan Generated: 2026-06-30 10:21 PT  ## Market Snapshot - Match: Mexico vs Ecuador | https://x.com/Alfred3o3/status/2072009472059560090 |
| x | x.com | market_data_or_odds | 2026-06-30T17:06:00Z | #France vs #Sweden #Kalshi Deep Dive Scan Generated: 2026-06-30 10:01 PT  ## Market Snapshot - Match: France vs Sweden - | https://x.com/Alfred3o3/status/2072003752522076598 |
| x | x.com | market_data_or_odds | 2026-07-02T22:51:00Z | #Switzerland vs #Algeria #Kalshi Deep Dive Scan Generated: 2026-07-02 13:12 PT  ## Market Snapshot - Match: Switzerland | https://x.com/Alfred3o3/status/2072815516327231583 |
| x | x.com | market_data_or_odds | 2026-07-02T20:04:00Z | #Portugal vs #Croatia #Kalshi Deep Dive Scan Generated: 2026-07-02 13:01 PT  ## Market Snapshot - Match: Portugal vs Cro | https://x.com/Alfred3o3/status/2072773432786493874 |
| x | x.com | market_data_or_odds | 2026-07-02T18:36:00Z | #Spain vs #Austria #Kalshi Deep Dive Scan Generated: 2026-07-02 11:33 PT  ## Market Snapshot - Match: Spain vs Austria - | https://x.com/Alfred3o3/status/2072751240166142259 |
| news | Squawka | market_data_or_odds | 2026-06-28T20:58:29Z | World Cup 2026 winner odds: Latest outright odds, favourites and market moves - Squawka | https://news.google.com/rss/articles/CBMihgFBVV95cUxQc3JyZ3Y1OEYzMUxidG0tWDMzSmw2RFdxVFI0NW1sb3JuNXhfdlVwWWozN1N3WUJSY0lITnNsbk1oaVFSTHMzckpZc1M4RVdCUV9PXzctNUVBUUR3a2hmUXVGOU93eHY1M2VNeHB6bHhjaXZWc3dvam5ldVVwNXFMcEtWSTc3dw?oc=5 |
| news | Squawka | market_data_or_odds | 2026-07-01T18:34:34Z | World Cup 2026 winner odds: Latest outright odds after Germany's round of 32 exit - Squawka | https://news.google.com/rss/articles/CBMihgFBVV95cUxPb0oxbGg2ZkN2NDQ1VGtpbi15a3pyTWN2emFlQTltaUhyQU1BSk9iWDZUVmczZXNYV3EtaXNyT3FkcU9BMktDNDI0ZVlGelVnc3NBNGlGNjRTNW1vQ2d0VGliWGc3cFNKa3VIMjd3Y2VOYktIQmdJUnQybkZIRXJ1M3piZGpFZw?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0650`
- Confidence: `0.5500`
- Edge: `-0.0005`
- Reasoning: Portugal appears to remain in contention, but the available evidence is mostly betting-odds roundups and prediction articles rather than official bracket/results confirmation or high-quality team news. The market price around 6.55% is broadly plausible for a strong contender still facing a difficult knockout path. There is no conservative edge large enough to justify buying YES, and buying NO also lacks edge because the NO price already implies Portugal is very unlikely to win.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.065,
  "market_probability": 0.0655,
  "edge": -0.0005,
  "confidence": 0.55,
  "reasoning": "Portugal appears to remain in contention, but the available evidence is mostly betting-odds roundups and prediction articles rather than official bracket/results confirmation or high-quality team news. The market price around 6.55% is broadly plausible for a strong contender still facing a difficult knockout path. There is no conservative edge large enough to justify buying YES, and buying NO also lacks edge because the NO price already implies Portugal is very unlikely to win.",
  "timeline_summary": "Newest evidence is pre-event or prediction/odds content from July 3, including Spain vs Portugal and latest Portugal odds articles. There is no decisive official post-event evidence establishing a materially different probability of Portugal winning the tournament.",
  "source_quality": "weak",
  "confidence_cap_reason": "Mostly aggregator, betting-roundup, prediction, and social sources; no official or decisive high-quality result/source, so confidence capped below trading threshold.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Portugal World Cup 2026 odds: Latest odds on Portugal to win the World Cup - Squawka",
      "url": "https://news.google.com/rss/articles/CBMihgFBVV95cUxPNHZleGtaeHdnTThqeW0zUkk0VUlqOFJhWk44RVJBb2ZKa2VFcGI3S2hfTFlhQkxBTWVrVV83aUI5ZGRvb1l5MzNiSFZ0YkVibVRpbGtEZmg5UjdZZmdEd2xzRkdjR3VHeFlXYmhkbl9veUJselk0Y0xNSk53czI2MzZsTC1Gdw?oc=5",
      "summary": "Recent odds-focused article specifically tracking Portugal's outright World Cup price, indicating Portugal is still a relevant contender."
    },
    {
      "source": "news",
      "title": "Portugal vs Croatia prediction for World Cup: Trade on Kalshi World Cup markets - sportingnews.com",
      "url": "https://news.google.com/rss/articles/CBMi6AFBVV95cUxNTEtzR0p0UmtIQkUtU2MtRGE3NnlhRjBDbGoxTUdGTjZ2Qk1NRGdqMnc2amZxS2Vkb0lBWEtEb044Mk...
```

## 11. Will Norway win the 2026 FIFA World Cup?

- Top market ID: `558951`
- Condition ID: `0x7b52405ad0e0d31bfe970940b67d77f24ecedeab8a2361c11148c02a006e325c`
- YES/NO price: `0.0185` / `0.9815`
- Duration: `71612 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/a252c480-65f4-48df-bd56-c48ba152cf2d.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558951`
- Selected condition: `0x7b52405ad0e0d31bfe970940b67d77f24ecedeab8a2361c11148c02a006e325c`
- Selected question: Will Norway win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Norway, 2026 FIFA World Cup, FIFA World Cup winner, Norway national football team, 2026 World Cup`
- Queries:
  - Norway 2026 FIFA World Cup odds
  - Will Norway win the 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup winner Norway
  - Norway national football team 2026 World Cup qualification
  - 2026 World Cup outright winner odds Norway

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Norway 2026 FIFA World Cup odds | 10 | 66 | news:ok(25), reddit:ok(0), truth_social:ok(25), x:ok(20) |
| Will Norway win the 2026 FIFA World Cup prediction market | 10 | 48 | news:ok(17), reddit:ok(0), truth_social:ok(25), x:ok(6) |
| 2026 FIFA World Cup winner Norway | 10 | 73 | news:ok(16), reddit:ok(14), truth_social:ok(25), x:ok(20) |
| Norway national football team 2026 World Cup qualification | 10 | 56 | news:ok(25), reddit:ok(4), truth_social:ok(25), x:ok(11) |

### Evidence Quality
- Results: `40` total, `40` dated, `39` fresh within 7d, `40` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-06-23T10:36:00+00:00` to `2026-07-02T22:18:09+00:00`
- Best source tier: `official`
- Source tiers: `official=2, market_data_or_odds=11, aggregator=9, social=17, unknown_or_secondary=1`
- Top publishers: `x.com=24, AL.com=2, Encyclopedia Britannica=2, USA Today=2, Crypto Briefing=1, FOX Sports Radio New Jersey=1, New York Post=1, Robinhood=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| x | x.com | official | 2026-07-02T15:28:00Z | The 86th minute has officially been a horror show for African teams at the 2026 FIFA World Cup. 💔💀  The Round of 32 de | https://x.com/ES_sportsnews/status/2072703953582911813 |
| news | UEFA.com | official | 2026-07-01T07:00:00Z | France at the World Cup 2026: Squad, fixtures, group and history - UEFA.com | https://news.google.com/rss/articles/CBMi1wFBVV95cUxOeUpNVURDQk9zTXVhLVlJUmlJU1FiNmh1TmZlZkxwb2RPMXdmSDZCSlVBRWtGWVItdlN4Vm9fSUFPX2JUY1pFQVJZZDVoMERDWkxBZ3hZcW9KMGlNM0RWLXlNbUR6WjMwaWxqbFRPYnBhVVhocHdIOFUtUGc2QTVYUzllNDFuNlRkbmp1TXdlLWRDNUx3WjZlSHM2VTlOdDd1aWhpbFdCZzQ3bjVySVBIM19qN2UxaHIxSFIyVjd3c3RBRVMyWldYNE5pMUd6ZzgyOFk3ZTNUSQ?oc=5 |
| x | x.com | market_data_or_odds | 2026-06-30T22:39:00Z | here are the current odds for the 2026 fifa world cup winner on polymarket. the prices represent the probability (e.g., | https://x.com/bankrbot/status/2072087593903374638 |
| x | x.com | market_data_or_odds | 2026-06-30T17:53:00Z | LIVE: Ivory Coast 0 x 1 Norway (⏱️45’).  🏆 FIFA World Cup 2026 ⚽️ Over 3.5 offsides 🎯 Odds: 3.31 💵 Stake: 1U  #Bettin | https://x.com/TheLions85Bets/status/2072015647085658446 |
| x | x.com | market_data_or_odds | 2026-06-30T16:49:00Z | ⚽ FIFA World Cup 2026  🇨🇮 Ivory Coast 🆚 🇳🇴 Norway  🎯 Match Winner: Norway ✅  💰 Odds: 2.24  #FifaWorldCup #Fifa202 | https://x.com/TRADYBOSS/status/2071999658835222684 |
| x | x.com | market_data_or_odds | 2026-06-30T09:18:00Z | ⚽️ Football International 🇨🇮 – FIFA World Cup 2026 Ivory Coast 🆚 Norway 📅 2026-06-30 \| ⏰ 18:00  Tip: BTTS Yes Odds: | https://x.com/bet9jatruetips/status/2071885958438674723 |
| x | x.com | market_data_or_odds | 2026-06-30T05:58:00Z | FIFA World Cup: Ivory Coast vs Norway Odds for June 30, 2026 footballmatchpreview.com/fif…  #Footballbettingtips #FIFAWo | https://x.com/asianconnect/status/2071835625305809283 |
| news | FOX Sports Radio New Jersey | market_data_or_odds | 2026-07-02T15:29:54Z | FIFA World Cup in New Jersey: Brazil vs Norway Odds, Spread, and Total - FOX Sports Radio New Jersey | https://news.google.com/rss/articles/CBMitgFBVV95cUxNdnlZSUtzd09sMUNGZGxZVkJxSzI4MWF1c0pzdEdDaVA0SVczb2FrTUR2UnYwMWh6ZXBuUlJlOGY2d2pBVl9hcE9ZTWxTQURPQ3dtUllDRVA0V1ljNVVsOHhsaEgzN0wzZUowVFlIVXFLTjhkQUNwMXYzTWVkVjZGNURiQ2ZRYzYzaU4yUzVCVlAwSjNNampMNy1DMnlMNDVoYmtKdXQ2c1YzM3lGTmFrX3AyZi1CUQ?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0180`
- Confidence: `0.5800`
- Edge: `-0.0005`
- Reasoning: Norway appears to still be alive after advancing to the Round of 16, but their next match is against Brazil, a materially stronger contender. The market price near 1.85% is broadly consistent with a long-shot team needing to win four more knockout matches, starting as an underdog. The available evidence is mostly betting previews, aggregators, and social posts rather than official tournament confirmation or high-quality analytical sources, so there is no conservative edge. Capital preservation favors no trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.018,
  "market_probability": 0.0185,
  "edge": -0.0005,
  "confidence": 0.58,
  "reasoning": "Norway appears to still be alive after advancing to the Round of 16, but their next match is against Brazil, a materially stronger contender. The market price near 1.85% is broadly consistent with a long-shot team needing to win four more knockout matches, starting as an underdog. The available evidence is mostly betting previews, aggregators, and social posts rather than official tournament confirmation or high-quality analytical sources, so there is no conservative edge. Capital preservation favors no trade.",
  "timeline_summary": "Post-event evidence from June 30/July 1 indicates Norway beat Ivory Coast 2-1 and advanced. Newer July 2 evidence is mostly pre-event coverage for Brazil vs Norway in the Round of 16 on July 5, not decisive for Norway winning the tournament.",
  "source_quality": "weak",
  "confidence_cap_reason": "Mostly aggregators, betting roundups, and social sources; no decisive official or high-quality source establishing a material edge.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Norway wins first World Cup knockout match, advances to Round of 16 - Crypto Briefing",
      "url": "https://news.google.com/rss/articles/CBMimgFBVV95cUxOT2VWUHdrVUU2SHVteER1VFhTc1pFNG1NdVhXWmNrVFdtTml1VTBKbHZJallsXzZSeWJMb0h0WDdRMDBKbHlxeEFxZmhMSnQ5cy1kUFdLODBQQ1U5d1ZRUHRyU1JhcExRRGMtUHJkeHBnQksyLUtZc1ZlYTlnQ3dGZTd3ZW85eExTR3VTM3VZVjVEc3QtWGpCSUl3?oc=5",
      "summary": "Reports Norway advanced to the Round of 16 after winning its first knockout match."
    },
    {
      "source": "x",
      "title": "Round of 16 FIFA World Cup 2026 so far… Brazil vs Norway",
      "url": "https://x.com/unknown240p/status/2072792286904393756",
      "summary": "Social post lists Brazil vs Norway as a Round of 16 matchup, supporting that Norway remains in the tournament."
    },
    {
      "source": "x",
      "tit...
```

## 12. Will Argentina win the 2026 FIFA World Cup?

- Top market ID: `558938`
- Condition ID: `0x0c4cd2055d6ea89354ffddc55d6dbcef9355748112ea952fc925f3db6a5c457f`
- YES/NO price: `0.1955` / `0.8045`
- Duration: `68255 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/c1f9dcba-9db6-4cf2-b609-13f03f0cd952.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558938`
- Selected condition: `0x0c4cd2055d6ea89354ffddc55d6dbcef9355748112ea952fc925f3db6a5c457f`
- Selected question: Will Argentina win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Argentina, 2026 FIFA World Cup, World Cup winner, Argentina national football team, FIFA World Cup 2026`
- Queries:
  - Argentina win 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup winner Argentina odds
  - Argentina national team 2026 World Cup futures
  - Will Argentina win the 2026 FIFA World Cup market
  - FIFA World Cup 2026 outright winner Argentina

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Argentina win 2026 FIFA World Cup prediction market | 10 | 62 | news:ok(15), reddit:ok(5), truth_social:ok(25), x:ok(20) |
| 2026 FIFA World Cup winner Argentina odds | 10 | 63 | news:ok(15), reddit:ok(6), truth_social:ok(25), x:ok(20) |
| Argentina national team 2026 World Cup futures | 10 | 46 | news:ok(15), reddit:ok(1), truth_social:ok(25), x:ok(6) |
| Will Argentina win the 2026 FIFA World Cup market | 10 | 76 | news:ok(29), reddit:ok(11), truth_social:ok(25), x:ok(20) |

### Evidence Quality
- Results: `40` total, `40` dated, `38` fresh within 7d, `40` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-06-09T07:00:00+00:00` to `2026-07-03T02:02:00+00:00`
- Best source tier: `subject_specialist`
- Source tiers: `subject_specialist=2, market_data_or_odds=24, aggregator=5, social=9`
- Top publishers: `x.com=16, FOX Sports=4, Action Network=2, ESPN=2, OregonLive.com=2, Squawka=2, 15% 🇪🇸 S=1, AL.com=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | ESPN | subject_specialist | 2026-07-02T15:19:00Z | Every team's championship odds for the 2026 World Cup - ESPN | https://news.google.com/rss/articles/CBMitgFBVV95cUxQTkdkNkZiX1VMMXZQY3lNT3pmSWt1OFkwaVFGN1hqY2lqX2hSbm9GZVhOMEdhRVNBY1dqbnFtVEh0LXM5RXNRNmFOYnZzVjRLczYxQlRBX2tXWlVkQS1RQ1pMWUJkRFZfd0pMWW1CWVU3ZDJFVGxtQm1zenAzd1pLeHp0R3huMU5pVmpuNHZPSHhjX29PZWdYemFLWE9VWG1OLWZXMmkxbTI4Ymt6QUF0NU1FUV9udw?oc=5 |
| news | ESPN | subject_specialist | 2026-06-28T14:15:00Z | 2026 World Cup: Best bets for the knockout round - ESPN | https://news.google.com/rss/articles/CBMiywFBVV95cUxOUVZDTVExVVJrdDhtV19YdkxVQ3lTRnFaTVl0SXA3dy1rdGdOemR5UkN4MDNWTWJRTHBYdVdweXQ0XzdJMEszcEMzcGhNTFRuVWtxYVNibWh6RXFEbkhrYmtnS091TXBtd2tiNldSWk5kcW1BZ2NrbmxqQ2JQM1ZBR0NFUF9PaWo1RGx0aGlCa2NoaWRZakx2OHZiMEwxMjlqdUNnQWd5eldaY090eG9UUUU1ekVmTVF1amJqWVVFRy1WWFViM0FaVDR6MA?oc=5 |
| x | x.com | market_data_or_odds | 2026-06-30T22:39:00Z | here are the current odds for the 2026 fifa world cup winner on polymarket. the prices represent the probability (e.g., | https://x.com/bankrbot/status/2072087593903374638 |
| x | x.com | market_data_or_odds | 2026-06-27T15:30:00Z | 📊 Market of the Day  "Will Argentina win the 2026 FIFA World Cup?"  Currently: 19% YES on polymarket  Track it live → m | https://x.com/MassPredict/status/2070892580942860359 |
| x | x.com | market_data_or_odds | 2026-07-02T23:13:00Z | What are Mexico's odds of winning the FIFA world cup tournament? This from ChatGPT..... Mexico's odds of winning the 202 | https://x.com/vbboyd/status/2072820940031824270 |
| x | x.com | market_data_or_odds | 2026-06-27T09:04:00Z | 🚨Prediction Market Alert!   @Polymarket  Implied probability for Argentina to win the 2026 FIFA World Cup is 18%, with | https://x.com/psycho24eth/status/2070795318242034115 |
| x | x.com | market_data_or_odds | 2026-06-26T18:05:00Z | One of the hottest prediction on @Polymarket right now is the 2026 FIFA World Cup winner.   Current odds:  🔸 France  18 | https://x.com/Mahdi00100/status/2070569062942339115 |
| news | FOX Sports | market_data_or_odds | 2026-07-02T02:53:00Z | 2026 World Cup Odds: France, Argentina Favored For Finals Rematch - FOX Sports | https://news.google.com/rss/articles/CBMimwFBVV95cUxPejRENDVxZnhmek9HSFhkNEpsUnA3Y2pZMXJaa0lUblVRMXBWaTU4UUNtQzZBZXVWMHhWdlJxOVI5cTByQUs2N1RsSjVWMkp4aVpURTBLYXFlcmp4Mi1UZTdVN21NN0J4cl83a2hYTldfT25yUEQ1Z2dyc1hLek5SeE1JUUhKOHYwNE9KT0JwbXFfT25yQXowMU9KUQ?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.1900`
- Confidence: `0.5800`
- Edge: `-0.0055`
- Reasoning: Argentina appears to remain a top contender and likely still alive, but the current YES price around 19.6% is already close to the available odds-implied championship range. The evidence is mostly betting-odds roundups and aggregators, with no decisive official or high-quality post-event information showing a material mispricing. With capital preservation as the priority, the small apparent edge is not tradable.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.19,
  "market_probability": 0.1955,
  "edge": -0.0055,
  "confidence": 0.58,
  "reasoning": "Argentina appears to remain a top contender and likely still alive, but the current YES price around 19.6% is already close to the available odds-implied championship range. The evidence is mostly betting-odds roundups and aggregators, with no decisive official or high-quality post-event information showing a material mispricing. With capital preservation as the priority, the small apparent edge is not tradable.",
  "timeline_summary": "Newest evidence from July 2-3, 2026 is pre-event or market/odds coverage around Argentina's upcoming knockout match against Cape Verde/Cabo Verde and updated tournament-winner odds. No post-event evidence establishes Argentina as eliminated or as having materially improved beyond market expectations.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Mostly odds articles and aggregators; no official decisive source, and market price is close to estimated probability.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Every team's championship odds for the 2026 World Cup - ESPN",
      "url": "https://news.google.com/rss/articles/CBMitgFBVV95cUxQTkdkNkZiX1VMMXZQY3lNT3pmSWt1OFkwaVFGN1hqY2lqX2hSbm9GZVhOMEdhRVNBY1dqbnFtVEh0LXM5RXNRNmFOYnZzVjRLczYxQlRBX2tXWlVkQS1RQ1pMWUJkRFZfd0pMWW1CWVU3ZDJFVGxtQm1zenAzd1pLeHp0R3huMU5pVmpuNHZPSHhjX29PZWdYemFLWE9VWG1OLWZXMmkxbTI4Ymt6QUF0NU1FUV9udw?oc=5",
      "summary": "Subject-specialist coverage of updated championship odds; supports Argentina being among the serious contenders but does not show a clear edge over the market price."
    },
    {
      "source": "news",
      "title": "2026 World Cup Odds: France, Argentina Favored For Finals Rematch - FOX Sports",
      "url": "https://news.google.com/rss/articles/CBMimwFBVV95cUxPejRENDVxZnhmek9HSFhkNEpsUnA3Y2pZMXJaa0lUblVRMXBWaTU4UUNtQzZBZXVWMHhWdlJxOVI5cTByQUs2N1RsSjVWMkp4aVpURTBLYXFl...
```

## 13. Will Algeria win the 2026 FIFA World Cup?

- Top market ID: `558969`
- Condition ID: `0x5a59d269c2b5108cd2f64c624e46ee2c8b5cfd88b882582565f927918315b6aa`
- YES/NO price: `0.0005` / `0.9995`
- Duration: `56834 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/b35988b8-dcde-43ab-80b7-4a39d7026b64.json`

### Market Selection
- Selected ID: `558969`
- Selected condition: `0x5a59d269c2b5108cd2f64c624e46ee2c8b5cfd88b882582565f927918315b6aa`
- Selected question: Will Algeria win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Algeria, 2026 FIFA World Cup, FIFA World Cup 2026 winner, Algeria national football team, World Cup 2026 qualification`
- Queries:
  - Algeria 2026 FIFA World Cup odds
  - Will Algeria win the 2026 FIFA World Cup prediction
  - Algeria national football team World Cup 2026 qualification
  - 2026 FIFA World Cup winner odds Algeria

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Algeria national football team World Cup 2026 qualification | 10 | 52 | news:ok(16), reddit:ok(7), truth_social:ok(25), x:ok(5) |
| 2026 FIFA World Cup winner odds Algeria | 10 | 48 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(9) |

### Evidence Quality
- Results: `20` total, `20` dated, `19` fresh within 7d, `19` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-04-01T14:18:00+00:00` to `2026-07-03T01:12:00+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=1, subject_specialist=1, market_data_or_odds=7, aggregator=7, social=3, unknown_or_secondary=1`
- Top publishers: `x.com=3, FOX Sports=2, USA Today=2, Athlon Sports=1, CBS Sports=1, ESPN=1, FanDuel=1, Fathom Journal=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The Guardian | wire_or_major | 2026-06-28T16:59:00Z | Late drama sends Austria and Algeria into World Cup knockouts to break Iran hearts - The Guardian | https://news.google.com/rss/articles/CBMimwFBVV95cUxQYzlBTXlaNGJkeEZialNrdV9IOTVnSGY3TGJ4OU5feDFSTlNIaU40VjUzY3VGRnZxTXQ4d3dILTRUSG9POWZ2VG5NTzd6ZDFXNUdpZWwyaDc5djYxdG1oakRqS2szdnE3aEtXN0h5TWllMk4xbU8xSE1Vc0tSMXFvQjJ3RmcxNC1OYzl0MmowTGtlZkV3UU05TW9ZOA?oc=5 |
| news | ESPN | subject_specialist | 2026-06-26T15:15:00Z | Why Algeria vs. Austria is 2026 World Cup's biggest grudge match - ESPN | https://news.google.com/rss/articles/CBMi0gFBVV95cUxPTE9tQ3J1eWNrWXhrZHBNa0Exd1MzdFhqbUktRjJnWnlMa0FqeDRkeWNrX2hkbk15dmVLNGQ2WWpRV21XVUZsTUJEcVhEMkd4RFQ4bVFTZ3EzZm42MndXc1hDTlVfY29HaUh2RDBJSTFJeG1XS09BdUx1eU5qRFFSR1RyVGU3U2xKazluS2RndDFxQkRIdEt3YjhScjlKb0ltaXlIbjZZelZiS2t2aXMwZzZXcVZ0NVg3bE91MXJ1VlRVZHE4ZzBtNUNxaWF4VEVzX0E?oc=5 |
| news | CBS Sports | market_data_or_odds | 2026-07-02T21:30:25Z | Switzerland vs. Algeria odds, prediction, time: 2026 World Cup Round of 32 picks from expert on 25-15 run - CBS Sports | https://news.google.com/rss/articles/CBMirgFBVV95cUxPLUFGQWVvTEpwYTdVNTdwNU5mbGd6Yk1jZ1NzUGZJVHcwS3dsX0RaZXN2ZHBGZXhwa0ozUDFtclhwZEkxTnFTdFMzSVdaaEUzTGE1T0J0djBQTW5UbkZJNWMzLVJzMmN1WVloUlBwYk1mX2k5M1hXRjdSOHpUdFlIZHVoU281b2U2bUFqSlpaekFDazZ4LVp1WWJrWVdHdHI2YkRxY2ZuUVpiaWlROXc?oc=5 |
| news | FanDuel | market_data_or_odds | 2026-07-03T01:12:00Z | Switzerland vs Algeria Prediction, Picks, Lineups & Best Bets Today World Cup 2026 - FanDuel | https://news.google.com/rss/articles/CBMixgFBVV95cUxNd3YySGQ2eFVYbGFSUVVXMUhhT2FXQ3ZmNmFlaUlkRnVBOGFDVUFUaDBrdUVyRUtnODV2Ri0wM245djZlcU9YSHZmM2R1RWNqQUtIRzlpRWQzdU82Q3JqWUtUbERlV3ZOTm8wRnRuYzFNRlBjdDZ2VUVGS0tLMjBKMG8xazdldWVwSUg5bmg1MTJpdUZWSkp2S3k1anM1ZVIwY21SMzBteFhVenpRUXJ1QjRRcVdKc3hCeFliaGk3T2RHMW1oQlE?oc=5 |
| news | New York Post | market_data_or_odds | 2026-07-02T22:00:00Z | Switzerland vs. Algeria World Cup prediction: Odds, picks, best bets for Round of 32 Thursday - New York Post | https://news.google.com/rss/articles/CBMixwFBVV95cUxOb1pZVEJUQkJDX2hJLXdEbkZ3c29nLWRyMlpYNEdWcGVmc0xtTDNCZUt6U1EzSHpGb2FvZ2dyTWxraU0xQWx0YUVGQTduLTFWUzgxWWpHNmpGNTFCMFJEcFZORnN4TG0yN1d4NUlCTjVIOUI1RHRQeVJZNS12djM1RnZHeTExYU5ZY3BMVVVPdmxFYlF2dVhCbGs2Z3dqcjQwc0lyTUd3NzVlMnFldjhpMkc4cjAyamREb2syVUxhTkhTcTlCdTFn?oc=5 |
| news | FOX Sports | market_data_or_odds | 2026-07-02T21:04:00Z | 2026 World Cup Round Of 16 Odds: Who's Favored To Advance? - FOX Sports | https://news.google.com/rss/articles/CBMieEFVX3lxTE05QWs1QkxTc2ctdUZhWHVCWVZEd09pWFd0eUhUN29wMUZSU3hoaU13c1V3X3VjZ2VIcXk5X0hKMzhGZlU2RWQxLWlNc0diN2cxYUJQNzVDd0dtNF9uNC1NR2lHMlZOM3FBUXB6ekV0ak1rUGdBejFPQdIBeEFVX3lxTE44Qy1YT2NsakpwWUoyU2RqRzg5UUoyOExITDR1M3dRaDVZNHg3NW5qWURTbGVmdVNhZDg1MW9WU3VRWUZDa2NVU3JvdmFYMGFfekV2dWZmV0dhbXVudVRjZEYtZ203VjEwLVRTcFVZLW1YOFJ6anJoMw?oc=5 |
| news | FOX Sports | market_data_or_odds | 2026-07-02T17:00:04Z | Switzerland vs. Algeria Prediction, Odds, Picks For World Cup Match - FOX Sports | https://news.google.com/rss/articles/CBMiowFBVV95cUxNWFk3YzdHYnRtOG55eE1FUGlrV1BNVWlFejVmS2Jvbk00aDZYOS1rX0tSUU1ick9fdnJLbXZKODUtX1ZvalBHdExIMDZENXFla09uaERoekQzeWhsYXEtTjl5QkRUU21RVHEzekJFSkRRZ1NHY0VDVTRkbDNXV21NbVdMLXNVZVJid2hRd1kwM25rd2VzcFdBSEJ3VWZvX3BLaENN0gGjAUFVX3lxTFBBYzdielZ2VWt3a1V3cHllanhJUktIR19uRDBFZlJUZ0lNUlBmVVc4WlJEbFZGU3ZtVmJSY0hqdkJzSG9jaGpKQnVkbkNPVGg2OEJVajV3QUlibjJqZUt3ZkE0aVVmd1JMMVhQeUg3cEFoekNranlrYzFScC1xUGFyUW5WUk9xOTl6SlJQTEJvWGtEU0w5TE9Pc2hocWV2ZnA4bEU?oc=5 |
| news | Yahoo Sports | market_data_or_odds | 2026-07-02T12:16:00Z | Switzerland vs Algeria Predictions, Odds & Best Bets: Today's World Cup Match - Yahoo Sports | https://news.google.com/rss/articles/CBMikgFBVV95cUxQc2tFR2RaU1pIYXBhQWpMYzhnR2hjYjBkQVpzSUI3RVVoUDk1S3FTMzJ4eS1kTGdrSzlRX1BvemlScU1feW5WX3JUWGpkeEZSWTJ2TENTb3pLRUJFWmFPQTZDMVFqM3Q2YVZuTGY3cmNlNzltRHUtOWJ2QmJhZWZ6V1pLbHZXRW93UnZJV29jaTFMZw?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0020`
- Confidence: `0.6000`
- Edge: `0.0015`
- Reasoning: Algeria appear to have reached the knockout stage and are scheduled to face Switzerland, so the YES outcome is still live. However, winning the World Cup from this position still requires multiple consecutive knockout wins against stronger opposition. The market YES price of 0.05% may be below a rough estimate, but the absolute edge is tiny and far below the conservative trading threshold. NO is already priced at 99.95%, leaving essentially no capital-preserving edge on that side either.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.002,
  "market_probability": 0.0005,
  "edge": 0.0015,
  "confidence": 0.6,
  "reasoning": "Algeria appear to have reached the knockout stage and are scheduled to face Switzerland, so the YES outcome is still live. However, winning the World Cup from this position still requires multiple consecutive knockout wins against stronger opposition. The market YES price of 0.05% may be below a rough estimate, but the absolute edge is tiny and far below the conservative trading threshold. NO is already priced at 99.95%, leaving essentially no capital-preserving edge on that side either.",
  "timeline_summary": "Post-event evidence from The Guardian on 2026-06-28 says Algeria reached the knockouts. Newer 2026-07-02 to 2026-07-03 evidence consists mostly of pre-event betting/preview articles for Switzerland vs Algeria in the knockout round, not proof of advancement beyond that match.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Probability estimate relies heavily on betting previews/aggregators and lacks official or decisive post-match evidence beyond Algeria reaching the knockouts.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Late drama sends Austria and Algeria into World Cup knockouts to break Iran hearts - The Guardian",
      "url": "https://news.google.com/rss/articles/CBMimwFBVV95cUxQYzlBTXlaNGJkeEZialNrdV9IOTVnSGY3TGJ4OU5feDFSTlNIaU40VjUzY3VGRnZxTXQ4d3dILTRUSG9POWZ2VG5NTzd6ZDFXNUdpZWwyaDc5djYxdG1oakRqS2szdnE3aEtXN0h5TWllMk4xbU8xSE1Vc0tSMXFvQjJ3RmcxNC1OYzl0MmowTGtlZkV3UU05TW9ZOA?oc=5",
      "summary": "Major-source post-event report indicating Algeria advanced from the group stage into the World Cup knockouts."
    },
    {
      "source": "news",
      "title": "Switzerland vs Algeria Prediction, Picks, Lineups & Best Bets Today World Cup 2026 - FanDuel",
      "url": "https://news.google.com/rss/articles/CBMixgFBVV95cUxNd3YySGQ2eFVYbGFSUVVXMUhhT2FXQ3ZmNmFlaUlkRnVBOGFDVUFUaDBrdUVy...
```

## 14. Will France win the 2026 FIFA World Cup?

- Top market ID: `558936`
- Condition ID: `0x9b6fef249040fd17e9c107955b37ac2c3e923509b6b0ff01cc463a331ddeb894`
- YES/NO price: `0.3425` / `0.6575`
- Duration: `63118 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/3b79f151-2951-4ca3-8a53-8680cfe76e7b.json`

### Market Selection
- Selected ID: `558936`
- Selected condition: `0x9b6fef249040fd17e9c107955b37ac2c3e923509b6b0ff01cc463a331ddeb894`
- Selected question: Will France win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `France, 2026 FIFA World Cup, World Cup winner, France national football team, 2026`
- Queries:
  - France 2026 FIFA World Cup winner prediction market
  - Will France win the 2026 FIFA World Cup market
  - 2026 FIFA World Cup winner France odds
  - France national football team 2026 World Cup futures
  - 2026 FIFA World Cup outright winner market France

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| France 2026 FIFA World Cup winner prediction market | 10 | 62 | news:ok(15), reddit:ok(5), truth_social:ok(25), x:ok(20) |
| Will France win the 2026 FIFA World Cup market | 10 | 75 | news:ok(19), reddit:ok(13), truth_social:ok(25), x:ok(20) |
| 2026 FIFA World Cup winner France odds | 10 | 62 | news:ok(15), reddit:ok(6), truth_social:ok(25), x:ok(19) |
| France national football team 2026 World Cup futures | 10 | 44 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(5) |

### Evidence Quality
- Results: `40` total, `40` dated, `36` fresh within 7d, `40` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-06-18T07:26:00+00:00` to `2026-07-02T22:27:00+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=1, subject_specialist=1, market_data_or_odds=27, aggregator=2, social=7, unknown_or_secondary=2`
- Top publishers: `x.com=16, FOX Sports=4, Bettors Insider=2, truthsocial.com=2, 15% 🇪🇸 S=1, 97.5 The Fanatic=1, Action Network=1, ESPN=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-07-02T18:31:24Z | 2026 FIFA Men's World Cup: How France made the Round of 32 - The New York Times | https://news.google.com/rss/articles/CBMitwFBVV95cUxNY19BRjhGNk82SGNUWXdHRjlmb2doSE5jMVJnWGx4Y05BZ0VEV1hpN3J1VHNjMWVJaFV5VkNtQ3FVQXJ2STBrcDhndzByQXpyU3Fqc0FvcjlhMGlPRTFtdE1OTFhaczU2UGIydW9XcGpXOHlqMXBWQVVxSmowQk9PdGJ0M3I1b2pTcFNhU3JxWnB0UjEzOGU1c2wxc1RTbG9QbnpITU1MVHlXU1l4UXRVTzVmd0VEVTQ?oc=5 |
| news | ESPN | subject_specialist | 2026-07-02T15:19:00Z | Every team's championship odds for the 2026 World Cup - ESPN | https://news.google.com/rss/articles/CBMitgFBVV95cUxQTkdkNkZiX1VMMXZQY3lNT3pmSWt1OFkwaVFGN1hqY2lqX2hSbm9GZVhOMEdhRVNBY1dqbnFtVEh0LXM5RXNRNmFOYnZzVjRLczYxQlRBX2tXWlVkQS1RQ1pMWUJkRFZfd0pMWW1CWVU3ZDJFVGxtQm1zenAzd1pLeHp0R3huMU5pVmpuNHZPSHhjX29PZWdYemFLWE9VWG1OLWZXMmkxbTI4Ymt6QUF0NU1FUV9udw?oc=5 |
| x | Winner Odds  The 2026 World Cup has drawn ~$3.8B across prediction markets since June 1, peaking n | market_data_or_odds | 2026-07-01T18:11:00Z | 2026 FIFA World Cup - Winner Odds  The 2026 World Cup has drawn ~$3.8B across prediction markets since June 1, peaking n | https://x.com/colypolybet/status/2072382697368965236 |
| x | x.com | market_data_or_odds | 2026-07-01T15:30:00Z | 📊 Market of the Day  "Will France win the 2026 FIFA World Cup?"  Currently: 33% YES on polymarket  Track it live → mass | https://x.com/MassPredict/status/2072342114545918068 |
| x | x.com | market_data_or_odds | 2026-06-30T22:39:00Z | here are the current odds for the 2026 fifa world cup winner on polymarket. the prices represent the probability (e.g., | https://x.com/bankrbot/status/2072087593903374638 |
| x | x.com | market_data_or_odds | 2026-06-30T04:37:00Z | 🔔 Alert triggered on #BetGram   Trader: 0xe9f7...00f9 Profile: polymarket.com/profile/0xe9f… Market: Will France win th | https://x.com/CryptoUndeleted/status/2071815406264758639 |
| news | Bettors Insider | market_data_or_odds | 2026-07-02T16:29:18Z | France Prediction Market Odds to Win the 2026 World Cup: Kalshi and Polymarket Data Ahead of Spain vs Austria and Portug... | https://news.google.com/rss/articles/CBMikgJBVV95cUxOT19lNU5INHlLb213RUZ1cTJVX0RUd0RUOEJoNG5pWnBlY3FNUFBWNk1qeHNaSUkxUzZKUTY4RnhSdjBYVS01NS0wQkc4ZndkVUFrR01EWlgySHZ6cXFpSm5GS0J6OXVTLWl6OGFtLXFNVnNma0U2UUxaeWEyZ1ZTMGd5RjlveXc0UkJEVzdRYWhrNVhTN0kzQnNXZ3hwQ1V0WUxMOW9BSFNsQVR1ZjY3TGtiZ2JNZi1wclBHbWphcDcyMTdKTThKNjIyU3pGWjFrUnYzQWx6NXlnODFaeUFkRFpKY2RQeXp5LTFJSjVaVmRvb2JvTFVVT1RoV3lXUlNuZklPVFNNYkZ3aTNRRHpFeml3?oc=5 |
| x | x.com | market_data_or_odds | 2026-06-28T19:44:00Z | 🐋 Verified size just hit a scored Polymarket market.  Will France win the 2026 FIFA World Cup?  Score: 9.5/10 Why it st | https://x.com/PolyLiquidBot/status/2071318718488166446 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.3100`
- Confidence: `0.6000`
- Edge: `-0.0325`
- Reasoning: France is confirmed alive in the knockout stage and is widely described as a top favorite, but the current YES price of 34.25% appears somewhat rich versus recent cross-market indications around 28.7% to 33%. A fair estimate around 31% leaves only a small NO edge, well below the conservative 8-point threshold. The evidence is mostly odds/aggregator/social rather than decisive match-result information, so capital preservation favors no trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.31,
  "market_probability": 0.3425,
  "edge": 0.0325,
  "confidence": 0.6,
  "reasoning": "France is confirmed alive in the knockout stage and is widely described as a top favorite, but the current YES price of 34.25% appears somewhat rich versus recent cross-market indications around 28.7% to 33%. A fair estimate around 31% leaves only a small NO edge, well below the conservative 8-point threshold. The evidence is mostly odds/aggregator/social rather than decisive match-result information, so capital preservation favors no trade.",
  "timeline_summary": "Newest relevant post-event fact: France has made the Round of 32 and has an upcoming knockout match against Paraguay. Newer odds articles and social flow show France as a leading favorite and some YES accumulation, but these are market sentiment, not decisive resolution evidence.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Evidence is mostly aggregators, odds roundups, market-data posts, and social flow; no decisive official result beyond France still being alive.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "2026 FIFA Men's World Cup: How France made the Round of 32 - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMitwFBVV95cUxNY19BRjhGNk82SGNUWXdHRjlmb2doSE5jMVJnWGx4Y05BZ0VEV1hpN3J1VHNjMWVJaFV5VkNtQ3FVQXJ2STBrcDhndzByQXpyU3Fqc0FvcjlhMGlPRTFtdE1OTFhaczU2UGIydW9XcGpXOHlqMXBWQVVxSmowQk9PdGJ0M3I1b2pTcFNhU3JxWnB0UjEzOGU1c2wxc1RTbG9QbnpITU1MVHlXU1l4UXRVTzVmd0VEVTQ?oc=5",
      "summary": "Major-source report indicates France reached the Round of 32, confirming they remain eligible to win."
    },
    {
      "source": "news",
      "title": "2026 World Cup Odds: France Strengthens Grip As Favorites; Spain, USA Rise - FOX Sports",
      "url": "https://news.google.com/rss/articles/CBMieEFVX3lxTE1mZHhGU0hWQmRpVVU0UUlEYmduSkxhVk94dGg5eEctenMzUjlHblB6TzBrLVBIUUwtZjk0UHJsVkVlVk5jUkpmSWlHTEtjWXV3T3EwR0IwT3dxSTV...
```

## 15. Will Colombia win the 2026 FIFA World Cup?

- Top market ID: `558947`
- Condition ID: `0xe99cc59f32b10d23acf196d1a0e8264ea30fca198428acadd3464b06ff60e771`
- YES/NO price: `0.0245` / `0.9755`
- Duration: `62700 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/f6307114-0b97-4f42-97e9-770ccfbd4fbe.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558947`
- Selected condition: `0xe99cc59f32b10d23acf196d1a0e8264ea30fca198428acadd3464b06ff60e771`
- Selected question: Will Colombia win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Colombia, 2026 FIFA World Cup, FIFA World Cup winner, Colombia national football team, 2026 World Cup`
- Queries:
  - Colombia 2026 FIFA World Cup winner odds
  - Will Colombia win the 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup outright winner Colombia
  - Colombia national football team 2026 World Cup chances

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Colombia 2026 FIFA World Cup winner odds | 10 | 52 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(13) |
| Will Colombia win the 2026 FIFA World Cup prediction market | 10 | 43 | news:ok(15), reddit:ok(1), truth_social:ok(25), x:ok(2) |
| 2026 FIFA World Cup outright winner Colombia | 10 | 42 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(4) |
| Colombia national football team 2026 World Cup chances | 10 | 49 | news:ok(16), reddit:ok(4), truth_social:ok(25), x:ok(5) |

### Evidence Quality
- Results: `40` total, `40` dated, `38` fresh within 7d, `39` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-05-19T16:28:00+00:00` to `2026-07-02T22:27:00+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=3, market_data_or_odds=21, aggregator=11, social=4, unknown_or_secondary=1`
- Top publishers: `x.com=6, Squawka=5, FOX Sports=4, AL.com=3, Yahoo Sports=3, Bergen Record=2, The New York Times=2, rg.org=2`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-07-02T21:33:23Z | 2026 FIFA Men's World Cup: How Colombia made the Round of 32 - The New York Times | https://news.google.com/rss/articles/CBMiugFBVV95cUxNaWNEWmFrMDlUcmRkNWpGWTQ1bENlcmRMSTJQWWlYN2QyTVNBeGlnUFdzYmZRUnNhV3hQanoxY2E4R0hRemJubkV4QUpQYnJQNW5uMjRyazlvNjl5aUNQTHNUN1BZTUY2LUlSODVSeUxvSDY1N3BXcFp3YWdIbXl5LUxrd1VHR0ZnSDk3UDRPUHJvTjBiMXVKd2p3UF9OVG1BUENNMlc2VjlaM2xvajQ4RGIzYWhYZ0lMNVE?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-02T21:33:23Z | 2026 FIFA Men's World Cup: How Colombia made the Round of 32 - The New York Times | https://news.google.com/rss/articles/CBMiugFBVV95cUxNaWNEWmFrMDlUcmRkNWpGWTQ1bENlcmRMSTJQWWlYN2QyTVNBeGlnUFdzYmZRUnNhV3hQanoxY2E4R0hRemJubkV4QUpQYnJQNW5uMjRyazlvNjl5aUNQTHNUN1BZTUY2LUlSODVSeUxvSDY1N3BXcFp3YWdIbXl5LUxrd1VHR0ZnSDk3UDRPUHJvTjBiMXVKd2p3UF9OVG1BUENNMlc2VjlaM2xvajQ4RGIzYWhYZ0lMNVE?oc=5 |
| news | Al Jazeera | wire_or_major | 2026-07-02T12:41:10Z | Portugal vs Croatia: FIFA World Cup – Ronaldo-Modric, prediction, team news - Al Jazeera | https://news.google.com/rss/articles/CBMivwFBVV95cUxQcWtqNTdLY3B4WUhVaHVpd3UzbnJiRG9uSmQ0MkFpZm9ObUlhMDllMTJWbjJheHhCZF9qbnJrSDMtQ19aSUlhRFBqYzBCV2QtMURvVC1JMTFiclZvS2FFVVVLWWxJRkNXZ01mNWotVE93aXQ1THRTbUstVi1uWlg2d0JzZkVYQWFKWmJxdlhXT2xXRy0zOFZxaE9VODA1SHBWdTZpU3JPNFJTbXhGNE5Pa204QXc4dWlLdVY5bThrY9IBxAFBVV95cUxOaUlIcVBxdnJfcjdQWk0zdV81blA5NXpseWVoamNHaFNtYWVlTnpVWE5SVWtObWp6UTg1cm9JaWlzYUpyUU4tM2xscU12Um9TZmx3U1E0b3JoSUFaNlJQSG4wcDAzcmJUdHZqeDdCZUhqRzhUSTVuZGxIdUV4US1BcVZLbXA0X2hCaUxtWEZYZXhyOE1INHlsdmJRSVdJbXMzU3lIdmdZZ2FUclBKMUlFV3F3TFQ2UVl0VHRxU1J3WEVDcHhV?oc=5 |
| x | x.com | market_data_or_odds | 2026-06-30T22:39:00Z | here are the current odds for the 2026 fifa world cup winner on polymarket. the prices represent the probability (e.g., | https://x.com/bankrbot/status/2072087593903374638 |
| news | AOL.com | market_data_or_odds | 2026-07-02T11:31:43Z | Who will win the World Cup 2026? Latest odds, favorites, predictions and FIFA rankings - AOL.com | https://news.google.com/rss/articles/CBMic0FVX3lxTE9KN3ZkOXhNc1VRRWhuZkdaV0RxQ2FXekxmeHNadGJhT0UzMy1ibXpBRzlIdGM4cVNuZF9NQUNMLXh6a2UwR3VZSS1Oc2p3Q2RISUhORHo2ampzX2VhUlllUy04MWNPWE5ENzBGSHh3T2lIYWM?oc=5 |
| news | Yahoo Sports | market_data_or_odds | 2026-07-01T16:35:15Z | How to watch Colombia-Ghana FIFA World Cup game in KC: Time, TV, betting odds - Yahoo Sports | https://news.google.com/rss/articles/CBMihwFBVV95cUxNcXdab0FtejBsZXB0UWRtdHgxamJBVS1qdEpqV0FfTk9UYkpzVkhrSUc4NHNveHZmSlAwbVBMNzN3S2otX1Z1SERiU0I5MllkemtKVVFtTHZnVVhKREN4Y0dpWFBFbU5vRUoxWENMZjhiYzBmM192ZUlKT0VWb2M1bHl1UTJoVmM?oc=5 |
| news | FOX Sports | market_data_or_odds | 2026-07-02T22:27:00Z | 2026 World Cup Odds: France Strengthens Grip As Favorites; Spain, USA Rise - FOX Sports | https://news.google.com/rss/articles/CBMieEFVX3lxTE1mZHhGU0hWQmRpVVU0UUlEYmduSkxhVk94dGg5eEctenMzUjlHblB6TzBrLVBIUUwtZjk0UHJsVkVlVk5jUkpmSWlHTEtjWXV3T3EwR0IwT3dxSTVFYmtkclotWURpQXpOVVNvdnJRcllpNEFqbTMzONIBeEFVX3lxTE40aldNZG1OMF8tZU4tVURfWkFsSUhPTFJBVjlxUnFYSDIwaEdZbGV0ZDVMZXBFV0tzQ0tDVXZEbngyYW5vM0JSU2RLX2pLNk1TZjd5bVFIR3JBQjhWc2l1clFNMTRYYWxLR3dheWNtT1lQaXhoTk40OA?oc=5 |
| news | Squawka | market_data_or_odds | 2026-07-02T09:23:45Z | Colombia World Cup 2026 odds: Latest odds on Colombia to win the World Cup - Squawka | https://news.google.com/rss/articles/CBMif0FVX3lxTE1iejhSVEc2dkE2TVVMZ3Vic2tWV195MWRZX1phS3liRldEVjBTRnItcEtxZGlzSFZxeGV3Wm9lY215SFJjREdiX09mcEdqbm9Jd2F0TEVfUFZtNlQwZmJwX3R2b2lybGtCSmpGa3RiYWRsZGFJS1RZLXExLTJudW8?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0300`
- Confidence: `0.5800`
- Edge: `0.0055`
- Reasoning: Colombia is still alive and has reached the Round of 32, so the YES probability is meaningfully above zero. However, the available evidence is mostly previews, odds roundups, and aggregator articles rather than decisive tournament-status or official bracket information. Current market price of 2.45% is close to a reasonable conservative estimate around 3.0%, leaving only a small edge that is far below the required threshold for a capital-preservation trade. No clear buy_yes or buy_no opportunity.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.03,
  "market_probability": 0.0245,
  "edge": 0.0055,
  "confidence": 0.58,
  "reasoning": "Colombia is still alive and has reached the Round of 32, so the YES probability is meaningfully above zero. However, the available evidence is mostly previews, odds roundups, and aggregator articles rather than decisive tournament-status or official bracket information. Current market price of 2.45% is close to a reasonable conservative estimate around 3.0%, leaving only a small edge that is far below the required threshold for a capital-preservation trade. No clear buy_yes or buy_no opportunity.",
  "timeline_summary": "Newest relevant evidence on July 2 is post-group-stage confirmation that Colombia made the Round of 32, while most other items are pre-event previews for Colombia vs Ghana or general outright-odds articles. There is no decisive evidence that Colombia has advanced further or been eliminated.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Mostly aggregator and betting-preview evidence; only one major-source item confirms Colombia reached the Round of 32, while outright-title probability remains inferential.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "2026 FIFA Men's World Cup: How Colombia made the Round of 32 - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMiugFBVV95cUxNaWNEWmFrMDlUcmRkNWpGWTQ1bENlcmRMSTJQWWlYN2QyTVNBeGlnUFdzYmZRUnNhV3hQanoxY2E4R0hRemJubkV4QUpQYnJQNW5uMjRyazlvNjl5aUNQTHNUN1BZTUY2LUlSODVSeUxvSDY1N3BXcFp3YWdIbXl5LUxrd1VHR0ZnSDk3UDRPUHJvTjBiMXVKd2p3UF9OVG1BUENNMlc2VjlaM2xvajQ4RGIzYWhYZ0lMNVE?oc=5",
      "summary": "Major-source report indicates Colombia reached the Round of 32, confirming they remain alive in the tournament."
    },
    {
      "source": "news",
      "title": "Colombia vs. Ghana Prediction: 2026 FIFA World Cup Preview and Best Bets - VSiN",
      "url": "https://news.google.com/rss/articles/CBMimwFBVV95cUxPZGVYOUN...
```

## 16. Will Ghana win the 2026 FIFA World Cup?

- Top market ID: `558967`
- Condition ID: `0x881a3ffa618b6ae0ab95a5637e310afb1afc2d99c921bfe3235b15eccfce0344`
- YES/NO price: `0.0005` / `0.9995`
- Duration: `58365 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/6dbdf3ef-2ac7-4158-81c3-95ffa178a9ef.json`

### Market Selection
- Selected ID: `558967`
- Selected condition: `0x881a3ffa618b6ae0ab95a5637e310afb1afc2d99c921bfe3235b15eccfce0344`
- Selected question: Will Ghana win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Ghana, 2026 FIFA World Cup, FIFA World Cup winner, Ghana national football team, World Cup 2026`
- Queries:
  - Ghana 2026 FIFA World Cup winner odds
  - Will Ghana win the 2026 FIFA World Cup prediction market
  - Ghana national football team 2026 World Cup chances
  - 2026 FIFA World Cup outright winner Ghana
  - Ghana World Cup 2026 qualification and odds

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Ghana 2026 FIFA World Cup winner odds | 10 | 57 | news:ok(25), reddit:ok(1), truth_social:ok(25), x:ok(8) |
| Ghana national football team 2026 World Cup chances | 10 | 52 | news:ok(16), reddit:ok(8), truth_social:ok(25), x:ok(5) |
| 2026 FIFA World Cup outright winner Ghana | 10 | 40 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(2) |

### Evidence Quality
- Results: `30` total, `30` dated, `28` fresh within 7d, `29` recent within 30d, `1` older than 365d, `0` missing dates
- Time range: `2025-03-24T12:05:00+00:00` to `2026-07-03T00:56:00+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=6, market_data_or_odds=13, aggregator=7, social=3, unknown_or_secondary=1`
- Top publishers: `Al Jazeera=4, x.com=3, Bleacher Report=2, FOX Sports=2, The New York Times=2, talkSPORT=2, AL.com=1, AOL.com=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-07-02T13:23:23Z | 2026 FIFA Men's World Cup: How Ghana made the Round of 32 - The New York Times | https://news.google.com/rss/articles/CBMitgFBVV95cUxNSEpCcjRnblZGYlJJTHhHWmRQbnNmbHE5Wm14TzhJUlZmbEw4U0FIbzhCbmFIbUdWR2tEM1NSMzV2SFhjQzBkbnBLamtIa1VxbkxaSWpwYXJxelc2NTd2NjA0T3Nad1oxdTI3WmFxVm1GZEduVFZONlRRMFktVjFDbWdUR3VUUUROWm1fMnlBSThmM21qSm9KSDAyczlLYWJJMmlFeDYwTnpGY3RnSWhiTWRTRUZLZw?oc=5 |
| news | Al Jazeera | wire_or_major | 2026-07-02T12:41:10Z | Portugal vs Croatia: FIFA World Cup – Ronaldo-Modric, prediction, team news - Al Jazeera | https://news.google.com/rss/articles/CBMivwFBVV95cUxQcWtqNTdLY3B4WUhVaHVpd3UzbnJiRG9uSmQ0MkFpZm9ObUlhMDllMTJWbjJheHhCZF9qbnJrSDMtQ19aSUlhRFBqYzBCV2QtMURvVC1JMTFiclZvS2FFVVVLWWxJRkNXZ01mNWotVE93aXQ1THRTbUstVi1uWlg2d0JzZkVYQWFKWmJxdlhXT2xXRy0zOFZxaE9VODA1SHBWdTZpU3JPNFJTbXhGNE5Pa204QXc4dWlLdVY5bThrY9IBxAFBVV95cUxOaUlIcVBxdnJfcjdQWk0zdV81blA5NXpseWVoamNHaFNtYWVlTnpVWE5SVWtObWp6UTg1cm9JaWlzYUpyUU4tM2xscU12Um9TZmx3U1E0b3JoSUFaNlJQSG4wcDAzcmJUdHZqeDdCZUhqRzhUSTVuZGxIdUV4US1BcVZLbXA0X2hCaUxtWEZYZXhyOE1INHlsdmJRSVdJbXMzU3lIdmdZZ2FUclBKMUlFV3F3TFQ2UVl0VHRxU1J3WEVDcHhV?oc=5 |
| news | Al Jazeera | wire_or_major | 2026-07-01T09:23:48Z | FIFA World Cup: Wednesday schedule, predictions and bracket update - Al Jazeera | https://news.google.com/rss/articles/CBMipAFBVV95cUxQdGxjdFg1X3NHLXlzeHFEZUdGMC1DUjZ5UGp3TWMzOGQ5N3k5Qk44THJNcjZNNTdQRk1pVG9lbEd6Rkh2enhDTzFNWTNXMWhfaU8zbEdOSVRqSDI5bnhYbXd5VVJPYjF2ZV9GQ29hS2VlM3J3YzZ3T0xkc1hIRFc5WldyY1ZMengwTlF3WGV1TzNQR0J5OEQ3cUNyS2wxT2JadXNaUNIBqgFBVV95cUxNMC0weVlCTmJvaFhlZDFOdHFqNVlEQkEwX2N5SFZya2dsRU90YkNHTTRKTXh3SHp1ZmZncVpYUjRwbmxqR0F2TGFxcVZic1QxR0o0cFVpbUtxMUdTVmFqcTJjQVpjM3BwNlFpSWJUVlZ5cjUzWkdyYUgzTVRSX0QtODhxMGNDZ0dMWUVFMXFpSWFOWGw5SkVRc3RkTU05WWhiQ3hWd0JBb2RLUQ?oc=5 |
| news | Al Jazeera | wire_or_major | 2026-06-27T09:37:39Z | FIFA World Cup 2026: Saturday schedule, Round of 32 standings, predictions - Al Jazeera | https://news.google.com/rss/articles/CBMitAFBVV95cUxNSFI0X0JUMm5yRVRYUXgtYWVnWktZbVhsVnlvN3k0ZjNSNmZxZ3Awb0ppXzVLeDByUU90Y3F4UkRjc2JyRGd6MWJpYzJDWTB3WVVIdFZIZkRtUWJuVlBnbEpEUzFISU5yNEJOMW02YXVseHd4U1NzaGV5YmEzUjhGSWlMNmtxWTBkR0xJQ1NRS0Y4YnRYUFZFN1lEa2VJdnBKMHdyckpGaExIR0U5YUsxWVVjN0TSAboBQVVfeXFMTmpnR1VjdzRnZFpSdXBqX3NzNU5LZmlkdE5wZjA3ZGk3UlM5M0NuZmZlZVVSUHFTUzVtaWY1VHJ3a3lRSzE1aXZPMGQ4YnY5Y2ViT3MxenJaRU9DbUtWbVZWS3B2QjI1ZUFfN0Ita0xOX2lQdUw2WEs0YktSbkVQdW15QUhsWjk4SDgtZU9vVkxaX1d3akxOZ0ViUnRoTTJUZmJoRkRQZFZQeWRnN0cyZ1VhREpncDFobUNR?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-03T00:56:00Z | The USMNT are on the rise: Re-ranking the 48 World Cup teams after day 21 - The Athletic - The New York Times | https://news.google.com/rss/articles/CBMihwFBVV95cUxPdEVvWWlYZURjWm91RmNiUkpZUUtPWnV2aXhQMENGQzhaOGFIcDFzbmNfaWRINWNMd2oyTGhKSTJfWVFhT2NwdkVfZWVwVUN4NHVZSC1Gb3JIQy1XWFZFaDd4T3RkRm4ycGgwbnZ2aDU5cHdUdFBQU3lJWEMwd2VvZ0tUVkhtQ00?oc=5 |
| news | Al Jazeera | wire_or_major | 2026-07-01T09:23:48Z | FIFA World Cup: Wednesday schedule, predictions and bracket update - Al Jazeera | https://news.google.com/rss/articles/CBMipAFBVV95cUxQdGxjdFg1X3NHLXlzeHFEZUdGMC1DUjZ5UGp3TWMzOGQ5N3k5Qk44THJNcjZNNTdQRk1pVG9lbEd6Rkh2enhDTzFNWTNXMWhfaU8zbEdOSVRqSDI5bnhYbXd5VVJPYjF2ZV9GQ29hS2VlM3J3YzZ3T0xkc1hIRFc5WldyY1ZMengwTlF3WGV1TzNQR0J5OEQ3cUNyS2wxT2JadXNaUNIBqgFBVV95cUxNMC0weVlCTmJvaFhlZDFOdHFqNVlEQkEwX2N5SFZya2dsRU90YkNHTTRKTXh3SHp1ZmZncVpYUjRwbmxqR0F2TGFxcVZic1QxR0o0cFVpbUtxMUdTVmFqcTJjQVpjM3BwNlFpSWJUVlZ5cjUzWkdyYUgzTVRSX0QtODhxMGNDZ0dMWUVFMXFpSWFOWGw5SkVRc3RkTU05WWhiQ3hWd0JBb2RLUQ?oc=5 |
| news | TNT Sports | market_data_or_odds | 2026-07-02T12:18:51Z | Colombia vs Ghana prediction tips and odds \| World Cup 2026 - TNT Sports | https://news.google.com/rss/articles/CBMioAFBVV95cUxNTGNQS2ZvSGdDaFV4eVZqR3Zyd1FtazRKWFBFOFJ3RjZwd0FkaURoLWhHX0ZIVVR1YzVlc2tfSklrNFZFOVE2VmpiaEUtV0EzTkZUVndNVFlvR2sybXlzWGoxbHh1Y28tamJVclJaRUlFUEJWWVhXOGk3bGdKSEpnQ1hmbzgzMXNhVXhyWmsxTDBYdXdMUFlrbnBBR1BGbUsy?oc=5 |
| news | Bleacher Report | market_data_or_odds | 2026-07-02T11:19:04Z | Colombia vs. Ghana Top Storylines, Odds, Live Stream for World Cup 2026 - Bleacher Report | https://news.google.com/rss/articles/CBMirgFBVV95cUxPalBCZXlyeEdjY0pkSWkzOEk5Q0RhT3F6OUlhVGl6OHl4Zl9ib2tjQ3JGYjJlNHRvWXN2azZETHBNZ2xoRTR5S2pUUVRPVnJycEZRSjlITWszU3VFcUo0YTR0LTNMc2h6X0doZ3hYNWFvRFlJS2tId2U0SFlIUUFtb2FEUnAwTWd4ZF92bUhDSmFLZGhQaTU2aDRPVnIzTC1WcW9Cb1M3dkdjLVlHdFE?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0050`
- Confidence: `0.6500`
- Edge: `0.0045`
- Reasoning: Ghana appear to still be alive and have reached the Round of 32, so the true YES probability is likely above the market's 0.05%. However, winning the World Cup still requires multiple knockout upsets, starting with Colombia, and available evidence does not support an estimate anywhere near the 8 percentage-point minimum edge required for a conservative buy_yes. Buying NO is also unattractive because NO is already priced at 99.95%, above my estimated fair NO probability of 99.5%. Capital preservation favors no trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.005,
  "market_probability": 0.0005,
  "edge": 0.0045,
  "confidence": 0.65,
  "reasoning": "Ghana appear to still be alive and have reached the Round of 32, so the true YES probability is likely above the market's 0.05%. However, winning the World Cup still requires multiple knockout upsets, starting with Colombia, and available evidence does not support an estimate anywhere near the 8 percentage-point minimum edge required for a conservative buy_yes. Buying NO is also unattractive because NO is already priced at 99.95%, above my estimated fair NO probability of 99.5%. Capital preservation favors no trade.",
  "timeline_summary": "Newest useful evidence is post-group-stage/early knockout coverage from July 2-3, 2026 indicating Ghana made the Round of 32 and are facing Colombia. This is post-event evidence for qualification to the knockout round, but not decisive evidence that Ghana are likely to win the tournament.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Tournament is ongoing and most outright/odds evidence is from aggregators or betting previews; no official or decisive source establishes a materially high Ghana title probability.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "2026 FIFA Men's World Cup: How Ghana made the Round of 32 - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMitgFBVV95cUxNSEpCcjRnblZGYlJJTHhHWmRQbnNmbHE5Wm14TzhJUlZmbEw4U0FIbzhCbmFIbUdWR2tEM1NSMzV2SFhjQzBkbnBLamtIa1VxbkxaSWpwYXJxelc2NTd2NjA0T3Nad1oxdTI3WmFxVm1GZEduVFZONlRRMFktVjFDbWdUR3VUUUROWm1fMnlBSThmM21qSm9KSDAyczlLYWJJMmlFeDYwTnpGY3RnSWhiTWRTRUZLZw?oc=5",
      "summary": "Major-publisher coverage indicates Ghana advanced to the Round of 32, confirming they remain alive in the tournament."
    },
    {
      "source": "news",
      "title": "Opening odds for Colombia vs. Ghana in the 2026 FIFA World Cup Round of 32 - DraftKings Network",
      "url": "https://news.googl...
```

## 17. Will Australia win the 2026 FIFA World Cup?

- Top market ID: `558958`
- Condition ID: `0x098e2be3df8ab529940c567819f8ef007cf007820e9d627642a5bbfaa42af372`
- YES/NO price: `0.0015` / `0.9985`
- Duration: `77140 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/888d3895-6424-4fa1-9e5a-7e2e808057ed.json`

### Market Selection
- Selected ID: `558958`
- Selected condition: `0x098e2be3df8ab529940c567819f8ef007cf007820e9d627642a5bbfaa42af372`
- Selected question: Will Australia win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Australia, 2026 FIFA World Cup, FIFA World Cup 2026 winner, Australia national football team, Socceroos, 2026 World Cup outright`
- Queries:
  - Australia 2026 FIFA World Cup winner odds
  - Socceroos 2026 World Cup outright betting odds
  - 2026 FIFA World Cup Australia prediction market
  - Will Australia win the 2026 FIFA World Cup
  - Australia national football team 2026 World Cup chances

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Australia 2026 FIFA World Cup winner odds | 10 | 51 | news:ok(15), reddit:ok(4), truth_social:ok(25), x:ok(8) |
| Socceroos 2026 World Cup outright betting odds | 10 | 38 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:timed_out(0) |
| 2026 FIFA World Cup Australia prediction market | 10 | 61 | news:ok(15), reddit:ok(11), truth_social:ok(25), x:ok(16) |
| Will Australia win the 2026 FIFA World Cup | 10 | 89 | news:ok(25), reddit:ok(20), truth_social:ok(25), x:ok(20) |

### Evidence Quality
- Results: `40` total, `40` dated, `31` fresh within 7d, `40` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-06-09T07:00:00+00:00` to `2026-07-03T01:18:00+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=1, subject_specialist=2, market_data_or_odds=20, aggregator=10, social=7`
- Top publishers: `x.com=7, FOX Sports=5, Robinhood=3, Squawka=3, AL.com=2, Before You Bet=2, DraftKings Network=2, CBS Sports=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-07-02T00:13:20Z | 2026 FIFA Men's World Cup: How Australia made the Round of 32 - The Athletic - The New York Times | https://news.google.com/rss/articles/CBMiuwFBVV95cUxNRVhPSF93T0Y4NVFjZ1RrdHAyRGJOY0ttNzlZaTlxYmRqRXdkaTh0S3lwaW5qSzI3Z1o1VkQya3B5QlM1N2doZmM0ZkdXTUl0VHNUZ2NIYS1hRlpZS3BLV1ZyaEZSVnVyLU1yLWlPZmpSUnNJRHFlUUZZLXZRSmU3UTJGWUVudHdKN0EtWWdZeVI1OGtZN2tNdTkxMU41QTRtWXlrdUdHa0FPNk1YV1hfNVYwblF0OXQ1OF84?oc=5 |
| news | Sky Sports | subject_specialist | 2026-07-02T23:31:44Z | World Cup 2026 bracket and knockout fixtures - who's facing who in the last 32 and route to final - Sky Sports | https://news.google.com/rss/articles/CBMi4wFBVV95cUxQT19ocmJUWUVZaUEzcVViay1mMlJvdEd5R0hCaFdEVG5NRzFNQUE0VkhhQXJRNjJCZXZiTmVGZUM0ZUFuYVV5RFMyOTExM2xYeC03YXRqTzhQajhWcWlCTHdKMnpRSFFMbUpBN1NvUGlfdDJGLU5KV1F1Ql9JWUgyR0xSZS10VGdxalNhaXUxQXliYk1FWmV5Tm1qdy1VRDZTWDYwSjhVM05PS1NOWUJmbDZiZFQ3bmlNdENuV04yV0JFVzdDaUVnWDdVcERtU05VUlNoVFJlRFNVejJxUVFMOEx5WQ?oc=5 |
| news | CBS Sports | market_data_or_odds | 2026-07-02T16:07:47Z | Australia vs. Egypt odds, prediction, time: 2026 World Cup Round of 32 picks from expert on 25-15 run - CBS Sports | https://news.google.com/rss/articles/CBMiqAFBVV95cUxOdEh4alNyUTBIMWtaX1VuUlZRdzlkbWV2eVRkOXJjM0QtWnNMRllXaUt1Ynp3eW1IUVBmWFBvSlFQNk12dXJOYlRLSmVtaGRWVFZiZ3lkTzZ0S28wUTZvMHJMZTVfTldaZDNhVXdxeFY5X25CUXczU1dWYmJvc2U4RlQ2ZWxNZ3RNY2FuTW9VaTVLLWVtOVU5UnJwZWRQblNZQU8teEdlU0o?oc=5 |
| news | TNT Sports | market_data_or_odds | 2026-07-02T15:14:06Z | Australia vs Egypt prediction tips and odds \| World Cup 2026 - TNT Sports | https://news.google.com/rss/articles/CBMiogFBVV95cUxPZ2pRT0lsSEtHVmVpeGtNT2VaNFpOOFJHSmRIaFM4S1huVlluam1UeGdYd1BUSzRsRU1fRko5RUNRMmgtcWQ0cEg4dmw4VDA3QWF0NjFMX0c1MnBzTnRLVFY1a0dsMW5hWUdfbktGaUxNUzFGcWhLWVJBWGRhQVgzakF6LVY1OVdhalVLTnNqU2EyaGxvYUZPRFBONXNsWGg2M2c?oc=5 |
| news | DraftKings Network | market_data_or_odds | 2026-06-27T18:57:00Z | Opening odds for Australia vs. Egypt in the 2026 FIFA World Cup Round of 32 - DraftKings Network | https://news.google.com/rss/articles/CBMiuwFBVV95cUxPOElBcHBqU1gwLXhOMV9JWnpZT1h3dnpaenp5YkU0c3dIc1V4RnVUMGlEOU1oNms2dWNaWDJJczV4UW11NnZHUTRxWDNnanBrTjNrZ085NnNDekxEVm5mQTlJQXY5RVhjeEhrNjM5X0d3c05FTS05X19sUldlbFpRRTFsM3prZFpfU0tNZWluNXdsdkU4Yi1OSFcwZmFvOGZWeFBUbktPbkZJc21icThNVXRXTFFVcDlqd2xv?oc=5 |
| news | The Big Lead | market_data_or_odds | 2026-07-02T17:48:26Z | Updated 2026 FIFA World Cup championship odds ahead of USA-Belgium - The Big Lead | https://news.google.com/rss/articles/CBMiaEFVX3lxTE9nQ1NsQ1dzcm9DMDVueUhPWXlFM2RvZzR2czBxVXlGbWF4X2RCcVRnakFpYlhOZk1DVjkzNUIyQy1DUTlEZTIzZU9TX0JKdjI5MVVJWmdUWHk1cVgxTUZqbXpmRVVWNUU3?oc=5 |
| news | FOX Sports | market_data_or_odds | 2026-07-02T22:27:00Z | 2026 World Cup Odds: France Strengthens Grip As Favorites; Spain, USA Rise - FOX Sports | https://news.google.com/rss/articles/CBMieEFVX3lxTE1mZHhGU0hWQmRpVVU0UUlEYmduSkxhVk94dGg5eEctenMzUjlHblB6TzBrLVBIUUwtZjk0UHJsVkVlVk5jUkpmSWlHTEtjWXV3T3EwR0IwT3dxSTVFYmtkclotWURpQXpOVVNvdnJRcllpNEFqbTMzONIBeEFVX3lxTE40aldNZG1OMF8tZU4tVURfWkFsSUhPTFJBVjlxUnFYSDIwaEdZbGV0ZDVMZXBFV0tzQ0tDVXZEbngyYW5vM0JSU2RLX2pLNk1TZjd5bVFIR3JBQjhWc2l1clFNMTRYYWxLR3dheWNtT1lQaXhoTk40OA?oc=5 |
| news | CryptoSlate | market_data_or_odds | 2026-06-25T23:38:00Z | Paraguay vs Australia World Cup 2026 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMid0FVX3lxTFBqZzJlYTBHZkZpTHVRU3hWblJJdmd1dmZpbjVoN1NKQmdySk5BV1VJTV9YNWljcklHeUx4QWQ5bWZMazRRdjlMRUV2WG1oYUQ4V3VVMllfVUs3LVVMX1RDMkppclZieFVJWkJyRkJ4YkJISDkwenc0?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0015`
- Confidence: `0.6800`
- Edge: `0.0000`
- Reasoning: Australia is still alive and has reached the Round of 32, so YES is not impossible. However, winning the World Cup still requires five consecutive knockout wins against increasingly strong opposition. The current 0.15% YES price is broadly consistent with a very long-shot contender still in the bracket. There is no conservative edge: buying YES fails the required edge threshold by a wide margin, and buying NO at 99.85% also offers essentially no margin of safety after fees/slippage and upset risk.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.0015,
  "market_probability": 0.0015,
  "edge": 0.0,
  "confidence": 0.68,
  "reasoning": "Australia is still alive and has reached the Round of 32, so YES is not impossible. However, winning the World Cup still requires five consecutive knockout wins against increasingly strong opposition. The current 0.15% YES price is broadly consistent with a very long-shot contender still in the bracket. There is no conservative edge: buying YES fails the required edge threshold by a wide margin, and buying NO at 99.85% also offers essentially no margin of safety after fees/slippage and upset risk.",
  "timeline_summary": "Newest relevant evidence from July 2-3 is post-group-stage / pre-Round-of-32: Australia has made the Round of 32 and is scheduled to face Egypt. There is no decisive post-event evidence that Australia has advanced further or been eliminated.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Probability estimate depends on odds/preview articles and bracket inference rather than official tournament-resolution evidence; many sources are aggregators or betting previews.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "2026 FIFA Men's World Cup: How Australia made the Round of 32 - The Athletic - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMiuwFBVV95cUxNRVhPSF93T0Y4NVFjZ1RrdHAyRGJOY0ttNzlZaTlxYmRqRXdkaTh0S3lwaW5qSzI3Z1o1VkQya3B5QlM1N2doZmM0ZkdXTUl0VHNUZ2NIYS1hRlpZS3BLV1ZyaEZSVnVyLU1yLWlPZmpSUnNJRHFlUUZZLXZRSmU3UTJGWUVudHdKN0EtWWdZeVI1OGtZN2tNdTkxMU41QTRtWXlrdUdHa0FPNk1YV1hfNVYwblF0OXQ1OF84?oc=5",
      "summary": "Major-source signal that Australia reached the Round of 32, confirming the World Cup title market is still live for Australia."
    },
    {
      "source": "news",
      "title": "World Cup 2026 bracket and knockout fixtures - who's facing who in the last 32 and route to final - Sky Sports",
      "url": "https://news.google.com/rss/articles/CBM...
```

## 18. Will Switzerland win the 2026 FIFA World Cup?

- Top market ID: `558974`
- Condition ID: `0x3a26ca6425e2d98f14935670bc22cdb0744defc6f6d83c65f8c413a921c5c70c`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `66310 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/68a7be9b-b5f7-4a0c-a149-183d0120413d.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558974`
- Selected condition: `0x3a26ca6425e2d98f14935670bc22cdb0744defc6f6d83c65f8c413a921c5c70c`
- Selected question: Will Switzerland win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Switzerland, 2026 FIFA World Cup, FIFA World Cup winner, Switzerland national football team, 2026 World Cup champion`
- Queries:
  - Switzerland 2026 FIFA World Cup winner odds
  - Will Switzerland win the 2026 FIFA World Cup
  - 2026 FIFA World Cup outright winner Switzerland
  - Switzerland national team 2026 World Cup predictions
  - FIFA World Cup 2026 champion betting odds Switzerland

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Switzerland 2026 FIFA World Cup winner odds | 10 | 49 | news:ok(15), reddit:ok(1), truth_social:ok(25), x:ok(9) |
| Will Switzerland win the 2026 FIFA World Cup | 10 | 85 | news:ok(23), reddit:ok(20), truth_social:ok(25), x:ok(20) |
| 2026 FIFA World Cup outright winner Switzerland | 10 | 39 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(1) |
| Switzerland national team 2026 World Cup predictions | 10 | 49 | news:ok(15), reddit:ok(3), truth_social:ok(25), x:ok(7) |

### Evidence Quality
- Results: `40` total, `40` dated, `38` fresh within 7d, `40` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-06-06T19:09:00+00:00` to `2026-07-03T01:51:00+00:00`
- Best source tier: `official`
- Source tiers: `official=1, wire_or_major=2, subject_specialist=1, market_data_or_odds=20, aggregator=7, social=9`
- Top publishers: `x.com=12, CBS Sports=4, FOX Sports=4, bolavip.com=3, FanDuel=2, New York Post=2, SportsLine=2, Action Network=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| x | x.com | official | 2026-06-28T21:23:00Z | Yes, it's official—Canada has made history! 🇨🇦⚽ As co-hosts of the 2026 FIFA World Cup, Canada advanced from Group B ( | https://x.com/Wilden_World/status/2071343749402075149 |
| news | Al Jazeera | wire_or_major | 2026-07-02T10:47:04Z | FIFA World Cup: Portugal vs Croatia prediction, schedules, round of 16 race - Al Jazeera | https://news.google.com/rss/articles/CBMisgFBVV95cUxOYjlxVFgzMjFPSU42NG5HR09KSDFyUF95cFFCTGNCdWYwSGYxbXJvc2xtc24xczR3aDV2eFFBR3V1TWlRemVYMlpfeXF6dFpoVUl2TFEtbnNOcFBMWFFqSUlvUlRJa0x4cVBnWk5XRVdrcEhOeWhlUHJwdElScU1RekpoY20xOTFNbmFXakFiQ0p6NUtSdGNnQUwyTlI2MUR5NVFxcW9mOVY1VVptQmZmWExn0gG3AUFVX3lxTFBsbDhnOGoxNUV4dmNacHgxTk1HN2pLSTJIbUhDY3IxV1g2M0RiWUJ0dHdHaFNWR2pKVE9wdGlxaEtYMG4wTHVCcGIzLTZCcDVfWEZ5WXZLbXVQUm9EUEEzbHBCclJlMXZ1NHY4UG5vQU1JOXd4NUxOeUVtWU43THk1N3VFZjRZNVpKX091T1RzQmJ0bGRKa2lzdkJRcUNUV1FRZDA3WGk2VWZtRUxzRWxjejBwMEcxNA?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-03T00:56:00Z | The USMNT are on the rise: Re-ranking the 48 World Cup teams after day 21 - The Athletic - The New York Times | https://news.google.com/rss/articles/CBMihwFBVV95cUxPdEVvWWlYZURjWm91RmNiUkpZUUtPWnV2aXhQMENGQzhaOGFIcDFzbmNfaWRINWNMd2oyTGhKSTJfWVFhT2NwdkVfZWVwVUN4NHVZSC1Gb3JIQy1XWFZFaDd4T3RkRm4ycGgwbnZ2aDU5cHdUdFBQU3lJWEMwd2VvZ0tUVkhtQ00?oc=5 |
| news | Sports Illustrated | subject_specialist | 2026-07-02T10:20:00Z | Switzerland vs. Algeria—World Cup: Preview, Predictions and Lineups - Sports Illustrated | https://news.google.com/rss/articles/CBMimAFBVV95cUxQTmxXLUpVOG9wc0pKSmhRdTJYajNaME1iaEg4S2Z3eWZXM1FIckVsdFNaOURGVGo0VjllUnJPM09YajA2ZG1jYkY5WUJKcUFiZFJISGNlaXRUVDh6QUFUamI3MVhVYmZtaFB6a1J1cXVlc1VhQkxNbzBadm83X1dKNXFhZ0czSkJSc002eUdnRjljZTNDRktiWQ?oc=5 |
| news | CBS Sports | market_data_or_odds | 2026-07-03T01:18:00Z | Switzerland vs. Algeria odds, prediction, time: 2026 World Cup Round of 32 picks by expert on 25-15 run - CBS Sports | https://news.google.com/rss/articles/CBMitwFBVV95cUxPVTEzM2tWcDFDZmhTQkxJek1hOVNUcVM4ZGtjc05IWGpDaUR5UW9mM1Z6ZmhkcWhpekgzNVowT1l4eTNRQ1RJYW1HeGlGWjRLSUFNemZJWGRUUzVmUlN3ZHFMQXBCZ2o0TzcwWEp6NEhJTFE4NG1hWTNYVFQweFpSb0RzU3RISGdldE82X2UzWTQxQ3dJd1czOXpzdzRQWkJYRW5YWTBaOE5qd2paZ3BaXzVWcDA0Wnc?oc=5 |
| news | SportsLine | market_data_or_odds | 2026-07-02T21:31:00Z | Switzerland vs. Algeria odds, predictions: 2026 World Cup Round of 32 picks from proven soccer expert - SportsLine | https://news.google.com/rss/articles/CBMi0AFBVV95cUxNaUlMS0t3Z1hkU1luX3puLVBXUWZmM29DOTJwV1V6aE1JZnJXR2ZzdWpnUnlTejJCYnhtLU5pT1c2UzZSWVAwRmwtcDJzb3BBSk10YzFHekVqbW92M0JwdTM2VG9idy1sYVhfcFdObk54akJVUkp3Y2pEbDIxdDZHczNqRlJoOWhld2pQVUViNTE2REVHS0dJaEFOR1NONk9IYnpsUGlsREtiM0NjdkFkMldfbVBwZEVSckdQMVZScHptMWZrNWI5OWZvR3VTLUdV?oc=5 |
| x | x.com | market_data_or_odds | 2026-06-30T22:39:00Z | here are the current odds for the 2026 fifa world cup winner on polymarket. the prices represent the probability (e.g., | https://x.com/bankrbot/status/2072087593903374638 |
| news | SportsLine | market_data_or_odds | 2026-07-02T21:31:00Z | Switzerland vs. Algeria odds, predictions: 2026 World Cup Round of 32 picks from proven soccer expert - SportsLine | https://news.google.com/rss/articles/CBMi0AFBVV95cUxNaUlMS0t3Z1hkU1luX3puLVBXUWZmM29DOTJwV1V6aE1JZnJXR2ZzdWpnUnlTejJCYnhtLU5pT1c2UzZSWVAwRmwtcDJzb3BBSk10YzFHekVqbW92M0JwdTM2VG9idy1sYVhfcFdObk54akJVUkp3Y2pEbDIxdDZHczNqRlJoOWhld2pQVUViNTE2REVHS0dJaEFOR1NONk9IYnpsUGlsREtiM0NjdkFkMldfbVBwZEVSckdQMVZScHptMWZrNWI5OWZvR3VTLUdV?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0080`
- Confidence: `0.5500`
- Edge: `0.0015`
- Reasoning: Switzerland appears to still be alive in the tournament and is preparing for a Round of 32 match against Algeria, but the evidence does not establish a materially higher title probability than the market. The current YES price implies about 0.65%; a reasonable conservative estimate is roughly 0.8%, reflecting Switzerland's survival into the knockout stage but limited evidence that they are a true contender. The edge is far below the 8 percentage point threshold for a conservative buy_yes, and buy_no cannot meet the required edge at a 99.35% NO price.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.008,
  "market_probability": 0.0065,
  "edge": 0.0015,
  "confidence": 0.55,
  "reasoning": "Switzerland appears to still be alive in the tournament and is preparing for a Round of 32 match against Algeria, but the evidence does not establish a materially higher title probability than the market. The current YES price implies about 0.65%; a reasonable conservative estimate is roughly 0.8%, reflecting Switzerland's survival into the knockout stage but limited evidence that they are a true contender. The edge is far below the 8 percentage point threshold for a conservative buy_yes, and buy_no cannot meet the required edge at a 99.35% NO price.",
  "timeline_summary": "Newest evidence from July 3 is pre-event coverage and odds/prediction content for Switzerland vs Algeria in the Round of 32, not post-event confirmation of advancement or elimination. No decisive official or high-quality source establishes that Switzerland has won, been eliminated, or become a top-tier title favorite.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Most evidence is betting previews, aggregators, or pre-event match analysis rather than decisive official/post-event information; confidence capped below 0.60.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Switzerland vs Algeria Prediction, Picks, Lineups & Best Bets Today World Cup 2026 - FanDuel",
      "url": "https://news.google.com/rss/articles/CBMixgFBVV95cUxNd3YySGQ2eFVYbGFSUVVXMUhhT2FXQ3ZmNmFlaUlkRnVBOGFDVUFUaDBrdUVyRUtnODV2Ri0wM245djZlcU9YSHZmM2R1RWNqQUtIRzlpRWQzdU82Q3JqWUtUbERlV3ZOTm8wRnRuYzFNRlBjdDZ2VUVGS0tLMjBKMG8xazdldWVwSUg5bmg1MTJpdUZWSkp2S3k1anM1ZVIwY21SMzBteFhVenpRUXJ1QjRRcVdKc3hCeFliaGk3T2RHMW1oQlE?oc=5",
      "summary": "Current same-day betting preview indicates Switzerland is still active and facing Algeria in the Round of 32."
    },
    {
      "source": "news",
      "title": "Switzerland vs. Algeria—World Cup: Preview, Predictions and...
```

## 19. Will Spain win the 2026 FIFA World Cup?

- Top market ID: `558934`
- Condition ID: `0x7976b8dbacf9077eb1453a62bcefd6ab2df199acd28aad276ff0d920d6992892`
- YES/NO price: `0.1265` / `0.8735`
- Duration: `71017 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/93b486d8-f2c2-4f6f-8024-8ac276b13a5f.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558934`
- Selected condition: `0x7976b8dbacf9077eb1453a62bcefd6ab2df199acd28aad276ff0d920d6992892`
- Selected question: Will Spain win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Spain, 2026 FIFA World Cup, World Cup winner, Spain national football team, 2026 World Cup`
- Queries:
  - Spain win 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup winner odds Spain
  - Spain national team 2026 World Cup outright winner market
  - Will Spain win the 2026 World Cup betting odds
  - 2026 FIFA World Cup champion Spain forecast

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Spain win 2026 FIFA World Cup prediction market | 10 | 66 | news:ok(25), reddit:ok(1), truth_social:ok(25), x:ok(20) |
| 2026 FIFA World Cup winner odds Spain | 10 | 62 | news:ok(15), reddit:ok(3), truth_social:ok(25), x:ok(20) |
| Spain national team 2026 World Cup outright winner market | 10 | 41 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(2) |
| Will Spain win the 2026 World Cup betting odds | 10 | 62 | news:ok(15), reddit:ok(2), truth_social:ok(25), x:ok(20) |

### Evidence Quality
- Results: `40` total, `40` dated, `39` fresh within 7d, `40` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-06-14T12:57:00+00:00` to `2026-07-03T01:09:00+00:00`
- Best source tier: `official`
- Source tiers: `official=1, wire_or_major=1, subject_specialist=1, market_data_or_odds=29, aggregator=4, social=4`
- Top publishers: `x.com=12, Squawka=5, CBS Sports=3, FOX Sports=2, ToffeeWeb=2, Yahoo Sports=2, talkSPORT=2, 15% 🇪🇸 S=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| x | x.com | official | 2026-06-25T06:07:00Z | Can Cape Verde advance to the next round?  I just placed my first bet on FIFA World Cup 2026 at @OmenX_Official.  If Cap | https://x.com/liebe19_/status/2070026176136134971 |
| news | The New York Times | wire_or_major | 2026-07-02T17:59:00Z | United States vs. Belgium 2026 World Cup odds: Americans in a toss-up to make quarterfinals - The New York Times | https://news.google.com/rss/articles/CBMikwFBVV95cUxPQkoyVnFtRzhFRXh5Y19SR1JQbTd0d2ZOM3BDYm9iQjBKbng5eVIzdzFCN3g5UGZrdExIdXhHckY5aUhFR3pHdWRfMThIVThfX2hGNnNzaWV4U2lqQy1BMk1BTHozYklNNS1sSnlDdi1zd05ReXVCaGx3OXpqZjJaamZnMmZvQnlYWWdQckJQNGFVR1E?oc=5 |
| news | ESPN | subject_specialist | 2026-07-02T15:19:00Z | Every team's championship odds for the 2026 World Cup - ESPN | https://news.google.com/rss/articles/CBMitgFBVV95cUxQTkdkNkZiX1VMMXZQY3lNT3pmSWt1OFkwaVFGN1hqY2lqX2hSbm9GZVhOMEdhRVNBY1dqbnFtVEh0LXM5RXNRNmFOYnZzVjRLczYxQlRBX2tXWlVkQS1RQ1pMWUJkRFZfd0pMWW1CWVU3ZDJFVGxtQm1zenAzd1pLeHp0R3huMU5pVmpuNHZPSHhjX29PZWdYemFLWE9VWG1OLWZXMmkxbTI4Ymt6QUF0NU1FUV9udw?oc=5 |
| x | x.com | market_data_or_odds | 2026-07-02T07:55:00Z | ⚽️ FIFA WORLD CUP 2026  🇪🇸 Spain vs Austria 🇦🇹 🗓 TODAY \| 18:00 UTC ➡️ Odds: [1.31] vs [9.50]  One game. One winner. | https://x.com/1Red_Casino/status/2072589855243018739 |
| x | x.com | market_data_or_odds | 2026-06-30T22:39:00Z | here are the current odds for the 2026 fifa world cup winner on polymarket. the prices represent the probability (e.g., | https://x.com/bankrbot/status/2072087593903374638 |
| news | Bergen Record | market_data_or_odds | 2026-07-02T18:14:00Z | Who will win the World Cup 2026? Latest favorites, odds after major upsets and winners - Bergen Record | https://news.google.com/rss/articles/CBMiuAFBVV95cUxOa1JlX2NFUnc5OWhFdURxSzZZb2tWYmFGNm15MDlfdzhQV1BlZ2lYU1JOOGs0dmhLb2FrMWp2djNPYTlaVy03SVM4ODVfVXkzWkF4aTVXOTJrQU1pNEhwaks5bG00OERSbGlYRlJBRDNLcGVqQW9GelRNRHdVLXlfa0JidHJqU2MtUnpjbmNmVG4xY0Y4SGVDOU95WjZPdXJFTEYxR1EwMkk5UlBQUmZ4LVBlLXYzUTBw?oc=5 |
| news | FOX Sports | market_data_or_odds | 2026-07-02T22:27:00Z | 2026 World Cup Odds: France Strengthens Grip As Favorites; Spain, USA Rise - FOX Sports | https://news.google.com/rss/articles/CBMieEFVX3lxTE1mZHhGU0hWQmRpVVU0UUlEYmduSkxhVk94dGg5eEctenMzUjlHblB6TzBrLVBIUUwtZjk0UHJsVkVlVk5jUkpmSWlHTEtjWXV3T3EwR0IwT3dxSTVFYmtkclotWURpQXpOVVNvdnJRcllpNEFqbTMzONIBeEFVX3lxTE40aldNZG1OMF8tZU4tVURfWkFsSUhPTFJBVjlxUnFYSDIwaEdZbGV0ZDVMZXBFV0tzQ0tDVXZEbngyYW5vM0JSU2RLX2pLNk1TZjd5bVFIR3JBQjhWc2l1clFNMTRYYWxLR3dheWNtT1lQaXhoTk40OA?oc=5 |
| x | x.com | market_data_or_odds | 2026-07-02T23:13:00Z | What are Mexico's odds of winning the FIFA world cup tournament? This from ChatGPT..... Mexico's odds of winning the 202 | https://x.com/vbboyd/status/2072820940031824270 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.1300`
- Confidence: `0.5500`
- Edge: `0.0065`
- Reasoning: Spain appears to remain a serious contender and may have advanced to a Spain vs Portugal matchup, but the evidence is mostly betting-odds coverage, previews, aggregators, and non-decisive market commentary. The market price around 12.35% is close to a reasonable estimate for a top contender still facing several knockout-stage hurdles. There is no conservative edge large enough to justify trading.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.13,
  "market_probability": 0.1235,
  "edge": 0.0065,
  "confidence": 0.55,
  "reasoning": "Spain appears to remain a serious contender and may have advanced to a Spain vs Portugal matchup, but the evidence is mostly betting-odds coverage, previews, aggregators, and non-decisive market commentary. The market price around 12.35% is close to a reasonable estimate for a top contender still facing several knockout-stage hurdles. There is no conservative edge large enough to justify trading.",
  "timeline_summary": "Newest items are July 3/July 2 betting previews and odds updates, including Spain vs Portugal prediction coverage and articles saying Spain has risen while France remains favorite. These are mostly pre-event or market-odds articles, not official post-tournament resolution evidence.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Evidence is dominated by odds roundups, aggregators, and previews rather than official bracket/result confirmation or robust independent modeling.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Spain vs Portugal World Cup prediction, picks, analysis - USA Today",
      "url": "https://news.google.com/rss/articles/CBMixgFBVV95cUxORVNFaDJFZGE4QTBNTTg4eXZfeFBhbTFMdHo0Ul94UWg3VWNVczV1QkVFUGZZV3ZXcW1aV3EzQ3c3TmVvVWVPek0xb2dLa01rOXBrVVBMUGFlNzJVWFVSMWNsa2dQRWw4MUVBVWdFcUlhTm9pejlkbmJCQmhQWGVXYjRHUHZyckxJRzQxMHR4ejJyNlBuVVJEc2lfMnZvbkxlX09XbHB4UTBaRjZKSXN3Y0swZEE3MTl4S0p1V0NDNl90VHRKTUE?oc=5",
      "summary": "Newest Spain-specific item suggests Spain is involved in a subsequent knockout matchup against Portugal, implying Spain remains relevant, but it is a prediction/picks article rather than decisive outcome evidence."
    },
    {
      "source": "news",
      "title": "2026 World Cup Odds: France Strengthens Grip As Favorites; Spain, USA Rise - FOX Sports",
      "url": "https://news.google.com/rss/articles/CBMieEFVX3lxTE1mZHhGU0hWQmRpVVU0UUlEYmduSkxhVk9...
```

## 20. Will Brazil win the 2026 FIFA World Cup?

- Top market ID: `558937`
- Condition ID: `0x30d55d8124ee1e12dabe89201badc45669b81dff69e4ce44d961f32878ec178a`
- YES/NO price: `0.0635` / `0.9365`
- Duration: `70532 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/a195ac6d-a179-400e-b887-b2893a27c23a.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558937`
- Selected condition: `0x30d55d8124ee1e12dabe89201badc45669b81dff69e4ce44d961f32878ec178a`
- Selected question: Will Brazil win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Brazil, 2026 FIFA World Cup, FIFA World Cup winner, Brazil World Cup 2026, 2026`
- Queries:
  - Brazil win 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup winner Brazil odds
  - Brazil 2026 World Cup futures market
  - FIFA World Cup 2026 outright winner Brazil
  - Brazil national team 2026 World Cup chances

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Brazil win 2026 FIFA World Cup prediction market | 10 | 62 | news:ok(15), reddit:ok(5), truth_social:ok(25), x:ok(20) |
| 2026 FIFA World Cup winner Brazil odds | 10 | 65 | news:ok(15), reddit:ok(8), truth_social:ok(25), x:ok(20) |
| Brazil 2026 World Cup futures market | 10 | 59 | news:ok(15), reddit:ok(1), truth_social:ok(25), x:ok(20) |
| FIFA World Cup 2026 outright winner Brazil | 10 | 49 | news:ok(15), reddit:ok(1), truth_social:ok(25), x:ok(10) |

### Evidence Quality
- Results: `40` total, `40` dated, `37` fresh within 7d, `40` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-06-09T12:30:00+00:00` to `2026-07-02T23:49:32+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=2, subject_specialist=1, market_data_or_odds=29, aggregator=3, social=5`
- Top publishers: `x.com=9, Squawka=8, FOX Sports=4, Crypto Briefing=2, The New York Times=2, 15% 🇪🇸 S=1, AL.com=1, Action Network=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-07-02T21:33:22Z | 2026 FIFA Men's World Cup: How Brazil made the Round of 32 - The New York Times | https://news.google.com/rss/articles/CBMitwFBVV95cUxQcG9UcWZXYkdaWEl5UmlQZzhsNWFzcVk1SmxKeDVMMW5mdm5CQXVKTGpxczNNRDJjNGVFdFlqc2JtXzJmSUdaaWRRVjByVWxkNVJpSlhxLWo0Q3J6TF9WdnZla3h3M2lDdDlfZUQ4amdBa3NPRy1wa0lNRmRQN0NDdWZrdFdBZ2RMQmM3S0MwcHZjU1RQMDJHSG13MWZZeVpndGduNTZfbkNKTnp5bERVN1pjYlFkNWs?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-02T23:49:32Z | 2026 FIFA Men's World Cup: How Scotland missed the Round of 32 - The Athletic - The New York Times | https://news.google.com/rss/articles/CBMiugFBVV95cUxQNk5Yc2V3bGxEbExjVVhNb0oyUDVqNmxadWQ5RGFySUJzYnIwejJ1SGlMOXRoS21aNWFzR1ZHLS1rZmdZdUdYZVY3NEhBS25xbl9zamhjU1NzRnduSUlCYndvdHZTX2hfMll2WkN2N3JIcFNra3B0N1M1Y0did29oN3pkdW9FcTRVTlJFcnh1SEx6TnVobUljeHkzQ3hnVngxS2FRWkVMc1ZPODBwWHV0UUM2X3Z6ZnRDS3c?oc=5 |
| news | ESPN | subject_specialist | 2026-07-02T15:19:00Z | Every team's championship odds for the 2026 World Cup - ESPN | https://news.google.com/rss/articles/CBMitgFBVV95cUxQTkdkNkZiX1VMMXZQY3lNT3pmSWt1OFkwaVFGN1hqY2lqX2hSbm9GZVhOMEdhRVNBY1dqbnFtVEh0LXM5RXNRNmFOYnZzVjRLczYxQlRBX2tXWlVkQS1RQ1pMWUJkRFZfd0pMWW1CWVU3ZDJFVGxtQm1zenAzd1pLeHp0R3huMU5pVmpuNHZPSHhjX29PZWdYemFLWE9VWG1OLWZXMmkxbTI4Ymt6QUF0NU1FUV9udw?oc=5 |
| x | x.com | market_data_or_odds | 2026-06-30T22:39:00Z | here are the current odds for the 2026 fifa world cup winner on polymarket. the prices represent the probability (e.g., | https://x.com/bankrbot/status/2072087593903374638 |
| news | Squawka | market_data_or_odds | 2026-07-02T08:46:05Z | Brazil World Cup 2026 outright odds: Latest prices after Selecao make final 16 - Squawka | https://news.google.com/rss/articles/CBMigwFBVV95cUxOUFJjMm02VnZSblFieDFtcjZfSkVEMDdSTUdYQVpuZHp1THg0NmxhWkxIYnc5M1A1cDZLQXJ5WjJ5X0VPbXd0V1JIOW8tTGY5cHJSUXVyZ19IekJMenBkeXNpTDR5R2hyejc0V0NkVkk5QUpiWHdvZE5XV09OT2wzNjRsMA?oc=5 |
| news | Squawka | market_data_or_odds | 2026-07-02T08:46:05Z | Brazil World Cup 2026 outright odds: Latest prices after Selecao make final 16 - Squawka | https://news.google.com/rss/articles/CBMigwFBVV95cUxOUFJjMm02VnZSblFieDFtcjZfSkVEMDdSTUdYQVpuZHp1THg0NmxhWkxIYnc5M1A1cDZLQXJ5WjJ5X0VPbXd0V1JIOW8tTGY5cHJSUXVyZ19IekJMenBkeXNpTDR5R2hyejc0V0NkVkk5QUpiWHdvZE5XV09OT2wzNjRsMA?oc=5 |
| x | 15% 🇪🇸 S | market_data_or_odds | 2026-06-25T12:20:00Z | After 2 weeks,  FIFA World Cup winner odds on polymarket look like this.   🇫🇷 France - 19% 🇦🇷 Argentina - 15% 🇪🇸 S | https://x.com/MtroX207/status/2070119887171916149 |
| news | Squawka | market_data_or_odds | 2026-07-01T18:34:34Z | World Cup 2026 winner odds: Latest outright odds after Germany's round of 32 exit - Squawka | https://news.google.com/rss/articles/CBMihgFBVV95cUxPb0oxbGg2ZkN2NDQ1VGtpbi15a3pyTWN2emFlQTltaUhyQU1BSk9iWDZUVmczZXNYV3EtaXNyT3FkcU9BMktDNDI0ZVlGelVnc3NBNGlGNjRTNW1vQ2d0VGliWGc3cFNKa3VIMjd3Y2VOYktIQmdJUnQybkZIRXJ1M3piZGpFZw?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0800`
- Confidence: `0.5800`
- Edge: `0.0165`
- Reasoning: Brazil appears to still be alive in the tournament and has reached at least the final 16, so YES has nonzero value. However, the current market price of 6.35% is reasonably close to an odds-based estimate for a strong contender that still must win four knockout matches. The evidence is mostly betting/aggregator coverage rather than official match reports or a clearly decisive current source, and the estimated edge is far below the conservative 8-point threshold for buying YES. NO also has no edge at the current price.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.08,
  "market_probability": 0.0635,
  "edge": 0.0165,
  "confidence": 0.58,
  "reasoning": "Brazil appears to still be alive in the tournament and has reached at least the final 16, so YES has nonzero value. However, the current market price of 6.35% is reasonably close to an odds-based estimate for a strong contender that still must win four knockout matches. The evidence is mostly betting/aggregator coverage rather than official match reports or a clearly decisive current source, and the estimated edge is far below the conservative 8-point threshold for buying YES. NO also has no edge at the current price.",
  "timeline_summary": "Newest relevant evidence is post-event/ongoing-tournament coverage from July 2, 2026 indicating Brazil is in the knockout rounds/final 16 and previewing Brazil vs Norway in the round of 16. Earlier evidence says Brazil made the Round of 32 and defeated Japan 2-1. No source indicates Brazil has been eliminated or has won the World Cup.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Most evidence is betting odds, aggregators, or secondary coverage; no official FIFA source or decisive high-quality current match status source is provided.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Brazil World Cup 2026 outright odds: Latest prices after Selecao make final 16",
      "url": "https://news.google.com/rss/articles/CBMigwFBVV95cUxOUFJjMm02VnZSblFieDFtcjZfSkVEMDdSTUdYQVpuZHp1THg0NmxhWkxIYnc5M1A1cDZLQXJ5WjJ5X0VPbXd0V1JIOW8tTGY5cHJSUXVyZ19IekJMenBkeXNpTDR5R2hyejc0V0NkVkk5QUpiWHdvZE5XV09OT2wzNjRsMA?oc=5",
      "summary": "Secondary odds coverage says Brazil made the final 16, supporting that Brazil remains alive."
    },
    {
      "source": "news",
      "title": "Brazil vs Norway World Cup round of 16 expert prediction, odds, preview",
      "url": "https://news.google.com/rss/articles/CBMixAFBVV95cUxPdTRVTUFtd0N0LUd6RUtqSmFPaXU1ZjBHLWxZY1Z2T2F4bDZBazVic1dEaV...
```

## 21. Will England win the 2026 FIFA World Cup?

- Top market ID: `558935`
- Condition ID: `0x375409bc5eeeff961e82b479caeccc20f33d15738e5bce1186d628aa3d9dfb1f`
- YES/NO price: `0.0765` / `0.9235`
- Duration: `63662 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/981f4ea7-e679-4f34-9454-7baf5ffc371d.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558935`
- Selected condition: `0x375409bc5eeeff961e82b479caeccc20f33d15738e5bce1186d628aa3d9dfb1f`
- Selected question: Will England win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `England, 2026 FIFA World Cup, World Cup winner, England national football team, FIFA World Cup 2026`
- Queries:
  - England win 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup winner England odds
  - Will England win the 2026 World Cup market
  - FIFA World Cup 2026 outright winner England
  - England national team 2026 World Cup chances

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| England win 2026 FIFA World Cup prediction market | 10 | 61 | news:ok(15), reddit:ok(2), truth_social:ok(25), x:ok(20) |
| Will England win the 2026 World Cup market | 10 | 82 | news:ok(19), reddit:ok(20), truth_social:ok(25), x:ok(19) |
| FIFA World Cup 2026 outright winner England | 10 | 47 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(9) |

### Evidence Quality
- Results: `30` total, `30` dated, `28` fresh within 7d, `30` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-06-04T18:55:00+00:00` to `2026-07-02T23:13:00+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=1, market_data_or_odds=18, aggregator=5, social=6`
- Top publishers: `Squawka=12, x.com=9, Crypto Briefing=2, ToffeeWeb=2, AL.com=1, Bettors Insider=1, FOX Sports=1, The Nizibizizbig Spherical Pattern Recognition Formula v3.1  June 26, 2026  As the expanded 48-tea=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| x | x.com | market_data_or_odds | 2026-07-02T15:30:00Z | 📊 Market of the Day  "Will England win the 2026 FIFA World Cup?"  Currently: 8% YES on polymarket  Track it live → mass | https://x.com/MassPredict/status/2072704478256513096 |
| news | Bettors Insider | market_data_or_odds | 2026-07-02T16:29:18Z | France Prediction Market Odds to Win the 2026 World Cup: Kalshi and Polymarket Data Ahead of Spain vs Austria and Portug... | https://news.google.com/rss/articles/CBMikgJBVV95cUxOT19lNU5INHlLb213RUZ1cTJVX0RUd0RUOEJoNG5pWnBlY3FNUFBWNk1qeHNaSUkxUzZKUTY4RnhSdjBYVS01NS0wQkc4ZndkVUFrR01EWlgySHZ6cXFpSm5GS0J6OXVTLWl6OGFtLXFNVnNma0U2UUxaeWEyZ1ZTMGd5RjlveXc0UkJEVzdRYWhrNVhTN0kzQnNXZ3hwQ1V0WUxMOW9BSFNsQVR1ZjY3TGtiZ2JNZi1wclBHbWphcDcyMTdKTThKNjIyU3pGWjFrUnYzQWx6NXlnODFaeUFkRFpKY2RQeXp5LTFJSjVaVmRvb2JvTFVVT1RoV3lXUlNuZklPVFNNYkZ3aTNRRHpFeml3?oc=5 |
| x | x.com | market_data_or_odds | 2026-07-02T23:13:00Z | What are Mexico's odds of winning the FIFA world cup tournament? This from ChatGPT..... Mexico's odds of winning the 202 | https://x.com/vbboyd/status/2072820940031824270 |
| news | Squawka | market_data_or_odds | 2026-07-01T09:09:19Z | England World Cup 2026 odds: Latest odds on England to win the World Cup - Squawka | https://news.google.com/rss/articles/CBMihAFBVV95cUxOb1Z1NnoycVU4bVM4UUtMTjF1TVV5amdrOUVub3dKVmVDcnR2NHl2UURzM0cxa1FCeWRTN2pnWEVEbmFCWm04M3RORURMbktPaVJhTmgxd2xlczFSenFWU3NRd2k5TzZVOFRFVXc1dGhrVEdmdHlIM3Q3dlRnVFFXb1p3MTM?oc=5 |
| news | Squawka | market_data_or_odds | 2026-07-01T18:34:34Z | World Cup 2026 winner odds: Latest outright odds after Germany's round of 32 exit - Squawka | https://news.google.com/rss/articles/CBMihgFBVV95cUxPb0oxbGg2ZkN2NDQ1VGtpbi15a3pyTWN2emFlQTltaUhyQU1BSk9iWDZUVmczZXNYV3EtaXNyT3FkcU9BMktDNDI0ZVlGelVnc3NBNGlGNjRTNW1vQ2d0VGliWGc3cFNKa3VIMjd3Y2VOYktIQmdJUnQybkZIRXJ1M3piZGpFZw?oc=5 |
| news | ToffeeWeb | market_data_or_odds | 2026-07-02T15:12:40Z | Favourites To Win The World Cup 2026: Odds & Contenders - ToffeeWeb | https://news.google.com/rss/articles/CBMia0FVX3lxTE1PT0FCbUtsWkIyUXZMVnM1Wk9XWTZlbHFkVFpENWViTnU2Z3hmSWZKeGNRNXpKMjNILVllX0dzcDZwVkl0MGdIaUcwV1IxYk16MnRUdC14aElIZ3I2dE9zS3hDaDk0NElYQmtF?oc=5 |
| news | Squawka | market_data_or_odds | 2026-07-02T22:18:09Z | Norway to win World Cup 2026 odds: Outright odds, top goalscorer and stage of elimination - Squawka | https://news.google.com/rss/articles/CBMihwFBVV95cUxOR3p5MURmZDIwc3RZbXNadGE5aW0zZFhmdk1oaGdPZGZFbjc5TGFCeDMybHBTZldmZmZobHUtXzV3TE40Z2tsUkdmc1BQcXlURUVRN3VnZGRIbHdOYWcxek9nQXZrN3hTRE5SMC1JVUUxVm9PWF9rVWJIcHR6US1xLWNMZjFSckE?oc=5 |
| news | Squawka | market_data_or_odds | 2026-07-02T21:10:07Z | Iran to win World Cup 2026 odds: Find outright odds, top goalscorer & odds to win Group G - Squawka | https://news.google.com/rss/articles/CBMijgFBVV95cUxPQkh6RHQ4YnVUVTZNMFZKU1dBR3c4UzFfT0dyb0NySmQtTXRISkFaQ3U1Q0Q0eV90eTBFbjBzNlVuUk15SjBPSjRySkx3c1UzdTBEM2VJWWhQcXNWYVlZQk0yVWwtMWtlQnhlY1ZWclYzOUo0STZVaTYwcUhpbnBqLW5VM21fcEVNZU9tdVln?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0800`
- Confidence: `0.5500`
- Edge: `0.0035`
- Reasoning: England appears to still be alive and roughly priced among the outside contenders, but the current YES price near 7.65% is close to the available odds/market signals. The evidence is mostly betting roundups, aggregators, crypto/blog-style coverage, and social posts rather than official or high-quality tournament reporting. There is no conservative edge large enough to justify buying YES or NO.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.08,
  "market_probability": 0.0765,
  "edge": 0.0035,
  "confidence": 0.55,
  "reasoning": "England appears to still be alive and roughly priced among the outside contenders, but the current YES price near 7.65% is close to the available odds/market signals. The evidence is mostly betting roundups, aggregators, crypto/blog-style coverage, and social posts rather than official or high-quality tournament reporting. There is no conservative edge large enough to justify buying YES or NO.",
  "timeline_summary": "Newest items from July 2 are post-event/market-odds updates indicating England advanced after beating DR Congo and is being priced for later rounds, but they are not decisive evidence that England is materially mispriced. FOX/Squawka items from July 1-2 suggest England is alive and favored over Mexico in the round of 16, while broader market chatter still places France and Argentina ahead.",
  "source_quality": "weak",
  "confidence_cap_reason": "Evidence is mostly aggregators, betting odds articles, crypto/blog coverage, and social-market commentary; no official or strong primary source materially changes the probability estimate.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "England World Cup 2026 odds: Latest outright odds after DR Congo comeback - Squawka",
      "url": "https://news.google.com/rss/articles/CBMihAFBVV95cUxPNmlGRmZKUHhCZnQzLVpKU1N2by1UclJLU0pNRFRBWUwwV3MzX3FsZWxZOWVaME5oZjJ2dGtyS0dGZjZORk44cDFvamhWRzNKcC1yQ1VyaGtNT2pjVVQyYVlyVnhad3ozcWE5UHhfaGdxdVVQaU9udE01dmhRMXlCQ3ZFN1g?oc=5",
      "summary": "Indicates England advanced after a comeback against DR Congo and remains in the outright winner market."
    },
    {
      "source": "news",
      "title": "2026 World Cup Odds: Mexico Opens As Underdog vs. England In Round of 16 - FOX Sports",
      "url": "https://news.google.com/rss/articles/CBMib0FVX3lxTE1lY3lQaGxnZVE0RncxWnRydk9Fd2N3MFRVQ05VRzlYRnJleVpBX2hsSmVHSElmcE4xYm8...
```

## 22. Will Jesus Christ return before 2027?

- Top market ID: `703258`
- Condition ID: `0x0b4cc3b739e1dfe5d73274740e7308b6fb389c5af040c3a174923d928d134bee`
- YES/NO price: `0.0185` / `0.9815`
- Duration: `54934 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/7a0800e6-1016-48af-949d-5ed101547a12.json`

### Market Selection
- Selected ID: `703258`
- Selected condition: `0x0b4cc3b739e1dfe5d73274740e7308b6fb389c5af040c3a174923d928d134bee`
- Selected question: Will Jesus Christ return before 2027?
- Matches top market: `true`

### Search Plan
- Keywords: `Jesus Christ, Second Coming, return of Jesus, before 2027, 2027 prophecy, Christian eschatology`
- Queries:
  - Jesus Christ return before 2027 prediction market
  - Second Coming before 2027 prediction market
  - Will Jesus return by 2027 market
  - 2027 Second Coming prophecy predictions
  - Jesus Christ return 2027 betting odds

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Jesus Christ return before 2027 prediction market | 10 | 60 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(20) |
| Second Coming before 2027 prediction market | 10 | 72 | news:ok(15), reddit:ok(20), truth_social:ok(25), x:ok(20) |
| Will Jesus return by 2027 market | 10 | 71 | news:ok(15), reddit:ok(12), truth_social:ok(25), x:ok(20) |
| 2027 Second Coming prophecy predictions | 10 | 58 | news:ok(15), reddit:ok(15), truth_social:ok(25), x:ok(10) |

### Evidence Quality
- Results: `40` total, `40` dated, `25` fresh within 7d, `27` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2025-10-06T07:00:00+00:00` to `2026-07-03T01:57:13+00:00`
- Best source tier: `market_data_or_odds`
- Source tiers: `market_data_or_odds=4, aggregator=7, social=8, unknown_or_secondary=21`
- Top publishers: `truthsocial.com=21, x.com=12, Fathom Journal=2, 2oceansvibe News=1, Charisma Magazine Online=1, CoinDCX=1, LiteFinance=1, NewsNation=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | LiteFinance | aggregator | 2026-06-30T07:00:00Z | Gold Price Forecast & Predictions for 2026, 2027, 2028–2030, 2040 and Beyond - LiteFinance | https://news.google.com/rss/articles/CBMiigFBVV95cUxQeElueWM4b01fQWpUbVpoOHdMYkw3SkQ5QldoaHBvSVh0QUhDeF9iTWZVM0NqZFV1cXg5QzRCU3NpM05kMkgtaEJUa2hvWTBrWTVSaEY1R2wyM1BkMnFXdHF6TnhqVF8tRXozYXBhMW16WnVWelhwOXBWT3ZnbnlTaDctU2RqYmlfVXc?oc=5 |
| news | CoinDCX | aggregator | 2026-06-29T09:30:00Z | Bitcoin (BTC) Price Prediction: Daily, Weekly 2026 - 2040 - CoinDCX | https://news.google.com/rss/articles/CBMickFVX3lxTE1MMzdaYXRIQnVJc3JFV1dKaGNMbzhoVUxFaHNNaDNOTGJuSUR0blBMUU5wMnBfNnJwNzJaRXVzTGtiMDVxZUR4UmtYWHdRR0drclVISnFNR0otQkctc0VBUWhSY05Oc2lKY2VBcXdDTnJOZw?oc=5 |
| x | x.com | social | 2026-07-02T13:22:00Z | x.com/i/article/207267120347… | https://x.com/TheZvi/status/2072672190936342910 |
| x | x.com | social | 2026-06-30T22:13:00Z | x.com/i/article/207190309420… | https://x.com/ddball67/status/2072081162772828626 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-02T17:48:58Z | Today I am declaring a National Scallops Day to celebrate an action taken by the National Oceanic and Atmospheric Admini... | https://truthsocial.com/@realDonaldTrump/posts/116851640807022172 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-01T16:19:16Z | BIG NEWS! Micron, a truly GREAT American Company, and one of the “HOTTEST” anywhere in the World, has announced a HISTOR... | https://truthsocial.com/@realDonaldTrump/posts/116845625781087003 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-03T01:57:13Z | 250 years ago, on the eve of America’s momentous vote for Independence, Caesar Rodney received word that he was urgently... | https://truthsocial.com/@realDonaldTrump/posts/116853560701003246 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-03T01:57:13Z | 250 years ago, on the eve of America’s momentous vote for Independence, Caesar Rodney received word that he was urgently... | https://truthsocial.com/@realDonaldTrump/posts/116853560701003246 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0010`
- Confidence: `0.6000`
- Edge: `-0.0175`
- Reasoning: There is no credible, high-quality post-event evidence that Jesus Christ has returned, and such an event would presumably be globally decisive if it occurred. However, the NO token is already priced at 0.9815, leaving only about 1.75 percentage points of estimated edge even under a very low YES probability. This is far below the required 8-point conservative-trading threshold, so capital preservation favors no trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.001,
  "market_probability": 0.0185,
  "edge": 0.0175,
  "confidence": 0.6,
  "reasoning": "There is no credible, high-quality post-event evidence that Jesus Christ has returned, and such an event would presumably be globally decisive if it occurred. However, the NO token is already priced at 0.9815, leaving only about 1.75 percentage points of estimated edge even under a very low YES probability. This is far below the required 8-point conservative-trading threshold, so capital preservation favors no trade.",
  "timeline_summary": "Newest items from July 2026 are unrelated political/social posts and do not establish any relevant post-event fact. Older items are prediction-market coverage or speculative/aggregated prophecy content, not decisive evidence.",
  "source_quality": "weak",
  "confidence_cap_reason": "Evidence is mostly aggregators, social posts, secondary sources, and irrelevant items; confidence capped at 0.60.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Will Jesus return this year? Prediction market resets wager for 2026 - NewsNation",
      "url": "https://news.google.com/rss/articles/CBMihAFBVV95cUxOWmtkcThNRG1SYXk2UUktR2FyM1ZJVDAwVWlLa05OSnBaVVAtM09rUWkwQmUteWlZczk2Y1IwaXhZNkQ0ZDVnQ0NQMjRIQnJaUHduNFdncUJiRUR5U09pdjVrdHVWX1JPTEkyS2F0UlZJZ0tSYldlajI2TWNqYzBjaDNWdV_SAYoBQVVfeXFMTUI5WUZjeVJISC1LUXdoWnlRU2pwbVZaanZKZHloUVU1MmpTTFNfRkhqZWh5Y2FZdVB1Ql9jWGs4RUFqbk1iazI1M09yNDI4LWFIMzZvVFE0Wkc2clB3ZnJFbWpWeVVnYUZyZ3NGNENnV0pSV3RBd3JDSDAxWFRxWHprSV9peFItRVVB?oc=5",
      "summary": "January 2026 article discusses the prediction market itself; it does not report that the event occurred."
    },
    {
      "source": "truth_social",
      "title": "Recent Truth Social posts from July 2026",
      "url": "https://truthsocial.com/@realDonaldTrump/posts/116853560701003246",
      "summary": "Newest provided posts are unrelated political and commemorative statements, providing no evidence for...
```

## 23. Will Oprah Winfrey win the 2028 Democratic presidential nomination?

- Top market ID: `559687`
- Condition ID: `0xe06a7e94cf2fa8dc2085b7610fe16e9be1cde6654f34d365c13da1149b276c61`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `78612 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/05ff2af3-aa1c-4667-ab23-f4389583a552.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559687`
- Selected condition: `0xe06a7e94cf2fa8dc2085b7610fe16e9be1cde6654f34d365c13da1149b276c61`
- Selected question: Will Oprah Winfrey win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Oprah Winfrey, 2028 Democratic presidential nomination, 2028 Democratic primaries, Democratic Party nominee 2028, US presidential election 2028`
- Queries:
  - Oprah Winfrey 2028 Democratic presidential nomination prediction market
  - Will Oprah Winfrey run for president in 2028 Democratic primary
  - 2028 Democratic presidential nominee Oprah Winfrey odds
  - 2028 Democratic primaries candidates Oprah Winfrey
  - Democratic Party 2028 nominee prediction market

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Oprah Winfrey 2028 Democratic presidential nomination prediction market | 10 | 37 | news:ok(13), reddit:ok(0), truth_social:ok(25), x:timed_out(0) |
| Will Oprah Winfrey run for president in 2028 Democratic primary | 10 | 40 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:timed_out(0) |
| 2028 Democratic presidential nominee Oprah Winfrey odds | 10 | 36 | news:ok(15), reddit:ok(1), truth_social:ok(25), x:timed_out(0) |
| 2028 Democratic primaries candidates Oprah Winfrey | 10 | 36 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(1) |

### Evidence Quality
- Results: `40` total, `40` dated, `30` fresh within 7d, `33` recent within 30d, `2` older than 365d, `0` missing dates
- Time range: `2025-02-03T18:02:00+00:00` to `2026-07-02T13:23:28+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=1, market_data_or_odds=3, aggregator=5, social=1, unknown_or_secondary=30`
- Top publishers: `truthsocial.com=30, CryptoSlate=2, The Coloradoan=2, facebook.com=2, DeFi Rate=1, NBC News=1, The Hill=1, x.com=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | CryptoSlate | market_data_or_odds | 2026-06-27T05:39:00Z | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| news | CryptoSlate | market_data_or_odds | 2026-06-27T05:39:00Z | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T21:09:31Z | I just spoke with Senator Roger Marshall, and informed him that the Great State of Kansas has been approved to be given ... | https://truthsocial.com/@realDonaldTrump/posts/116841104752414661 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-02T13:23:28Z | How about this? Micron, a GREAT American Company, announced that they are putting in 250 Million Dollars into the Trump ... | https://truthsocial.com/@realDonaldTrump/posts/116850596821921968 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-01T16:19:16Z | BIG NEWS! Micron, a truly GREAT American Company, and one of the “HOTTEST” anywhere in the World, has announced a HISTOR... | https://truthsocial.com/@realDonaldTrump/posts/116845625781087003 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T23:34:29Z | I just spoke with Governor Brian Kemp, and informed him that the Great State of Georgia has been approved to be given $3... | https://truthsocial.com/@realDonaldTrump/posts/116841674801545467 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T23:11:26Z | Congratulations to Rachel Campos-Duffy on her new book, “All American Patriotism: Celebrating 250 Years of America’s Gre... | https://truthsocial.com/@realDonaldTrump/posts/116841584133441515 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T22:09:22Z | I am pleased to announce that the Great State of Louisiana has been approved to be given $8.6 Million Dollars in its Dis... | https://truthsocial.com/@realDonaldTrump/posts/116841340114529127 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0030`
- Confidence: `0.5500`
- Edge: `-0.0045`
- Reasoning: Oprah Winfrey winning the 2028 Democratic nomination appears extremely unlikely absent evidence that she is running, organizing, polling competitively, or being treated as a serious candidate by high-quality political sources. However, the NO price is already 0.9925, leaving only about 0.45 percentage points of estimated edge, far below the 8-point threshold for a conservative trade. The provided evidence is mostly irrelevant social posts and one aggregator/odds article, so this is not strong enough for a capital-preservation trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.003,
  "market_probability": 0.0075,
  "edge": 0.0045,
  "confidence": 0.55,
  "reasoning": "Oprah Winfrey winning the 2028 Democratic nomination appears extremely unlikely absent evidence that she is running, organizing, polling competitively, or being treated as a serious candidate by high-quality political sources. However, the NO price is already 0.9925, leaving only about 0.45 percentage points of estimated edge, far below the 8-point threshold for a conservative trade. The provided evidence is mostly irrelevant social posts and one aggregator/odds article, so this is not strong enough for a capital-preservation trade.",
  "timeline_summary": "The only relevant item is a 2026-06-27 pre-event odds/prediction-market article. Newer items are unrelated Truth Social posts about Trump administration actions and Republican politics, not decisive evidence about Oprah or the 2028 Democratic nomination.",
  "source_quality": "weak",
  "confidence_cap_reason": "Evidence is mostly aggregator/social/secondary and lacks high-quality, candidate-specific reporting.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate",
      "url": "https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5",
      "summary": "Aggregator/market-odds article relevant to 2028 Democratic nominee pricing, but not decisive evidence that Oprah is or is not a serious candidate."
    }
  ],
  "opposing_evidence": []
}
```

## 24. Will LeBron James win the 2028 US Presidential Election?

- Top market ID: `561251`
- Condition ID: `0x836b850fc838195374862551a36f1c8691d96ff01e58b0a071f0fc1a0e357fb1`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `52639 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/24f1271f-fa75-42ec-a608-e5e39582f742.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561251`
- Selected condition: `0x836b850fc838195374862551a36f1c8691d96ff01e58b0a071f0fc1a0e357fb1`
- Selected question: Will LeBron James win the 2028 US Presidential Election?
- Matches top market: `true`

### Search Plan
- Keywords: `LeBron James, 2028 US Presidential Election, United States presidential election 2028, LeBron James 2028 president, 2028 election winner`
- Queries:
  - LeBron James 2028 US Presidential Election
  - Will LeBron James run for president in 2028
  - 2028 United States presidential election candidates LeBron James
  - LeBron James presidential campaign 2028
  - 2028 US presidential election winner prediction market

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| LeBron James 2028 US Presidential Election | 10 | 58 | news:ok(15), reddit:ok(6), truth_social:ok(25), x:ok(14) |
| Will LeBron James run for president in 2028 | 10 | 61 | news:ok(15), reddit:ok(20), truth_social:ok(25), x:ok(5) |
| 2028 United States presidential election candidates LeBron James | 10 | 42 | news:ok(15), reddit:ok(1), truth_social:ok(25), x:ok(1) |
| LeBron James presidential campaign 2028 | 10 | 48 | news:ok(15), reddit:ok(6), truth_social:ok(25), x:ok(6) |

### Evidence Quality
- Results: `40` total, `40` dated, `28` fresh within 7d, `29` recent within 30d, `3` older than 365d, `0` missing dates
- Time range: `2017-09-28T07:31:00+00:00` to `2026-07-02T13:23:28+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=1, market_data_or_odds=6, aggregator=3, social=8, unknown_or_secondary=22`
- Top publishers: `truthsocial.com=22, x.com=12, CNN=2, CryptoSlate=1, The Guardian=1, USA Today=1, it'=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| x | x.com | market_data_or_odds | 2026-07-01T13:01:00Z | 🚨 $175K. One trade. "Will LeBron James win the 2028 US Presidential Election?"  Insider or sharp? 👀  💰 Polymarket — b | https://x.com/FlowPredict_io/status/2072304662758281693 |
| news | CryptoSlate | market_data_or_odds | 2026-06-30T23:39:00Z | Presidential Election Winner 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMigwFBVV95cUxPZkxlbXBTTHNoQTNEOE9EVTJGTUtMbTEybmxKUldCLTlLQkg1SmFGZndjQXVGUFRGUzV0SzNydDdmSXBQS09XYXYxUjVSY0JxclBkYkVpTGlLS1N4UEloRlZ4QU1Pd2NLRlFSazl5SlE3MGlZVms3X1hyYUkzalNCX3pLQQ?oc=5 |
| news | CNN | aggregator | 2026-06-30T22:24:16Z | Vance says he believes AOC will be leading Democratic candidate in 2028 - CNN | https://news.google.com/rss/articles/CBMiaEFVX3lxTE1QNE5IMmxIcHRueVR4N1MtOXdnRXlOZVpyWkFxZTZXcmVVNUV1bTEwY2x6Q0FCYThDVjJYV21LbnpuRjJJMFB5VHZqc1FhdVdkUkhLQVZoSkctVUtFb2YxQU1wcWVxWWNT?oc=5 |
| news | CNN | aggregator | 2026-06-30T22:24:16Z | Vance says he believes AOC will be leading Democratic candidate in 2028 - CNN | https://news.google.com/rss/articles/CBMiaEFVX3lxTE1QNE5IMmxIcHRueVR4N1MtOXdnRXlOZVpyWkFxZTZXcmVVNUV1bTEwY2x6Q0FCYThDVjJYV21LbnpuRjJJMFB5VHZqc1FhdVdkUkhLQVZoSkctVUtFb2YxQU1wcWVxWWNT?oc=5 |
| x | x.com | social | 2026-07-01T08:21:00Z | 🚨 A trader just increased their position by $350K on "Will LeBron James win the 2028 US Presidential Election?"  👤 0xe | https://x.com/FlowPredict_io/status/2072234048336937177 |
| x | x.com | social | 2026-06-30T23:33:00Z | 🚨 $250K position increased — "Will LeBron James win the 2028 US Presidential Election?"  This wallet is loading up  👤 | https://x.com/FlowPredict_io/status/2072101370237231385 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T21:09:31Z | I just spoke with Senator Roger Marshall, and informed him that the Great State of Kansas has been approved to be given ... | https://truthsocial.com/@realDonaldTrump/posts/116841104752414661 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-02T13:23:28Z | How about this? Micron, a GREAT American Company, announced that they are putting in 250 Million Dollars into the Trump ... | https://truthsocial.com/@realDonaldTrump/posts/116850596821921968 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0010`
- Confidence: `0.5800`
- Edge: `-0.0055`
- Reasoning: LeBron James winning the 2028 U.S. presidential election remains an extremely low-probability outcome, with no high-quality evidence of a campaign, nomination path, or major political organization. However, the NO price is already 0.9935, leaving only about 0.55 percentage points of estimated edge, far below the required 8-point threshold for a conservative buy_no. The available evidence is mostly market chatter, aggregator odds coverage, and unrelated political posts, so capital preservation favors no trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.001,
  "market_probability": 0.0065,
  "edge": 0.0055,
  "confidence": 0.58,
  "reasoning": "LeBron James winning the 2028 U.S. presidential election remains an extremely low-probability outcome, with no high-quality evidence of a campaign, nomination path, or major political organization. However, the NO price is already 0.9935, leaving only about 0.55 percentage points of estimated edge, far below the required 8-point threshold for a conservative buy_no. The available evidence is mostly market chatter, aggregator odds coverage, and unrelated political posts, so capital preservation favors no trade.",
  "timeline_summary": "Newest relevant items are pre-event speculation and market-flow chatter from Jun 30-Jul 1, 2026; there is no post-event or decisive evidence because the 2028 election has not occurred and no reliable source shows LeBron as a serious declared candidate.",
  "source_quality": "weak",
  "confidence_cap_reason": "Evidence is mostly aggregators/social/secondary sources and not decisive.",
  "supporting_evidence": [
    {
      "source": "x",
      "title": "Trader increased position on LeBron 2028 market",
      "url": "https://x.com/FlowPredict_io/status/2072234048336937177",
      "summary": "Social post reports a large trader increased a Polymarket position, but does not establish real-world electoral viability or candidacy."
    },
    {
      "source": "x",
      "title": "$250K position increased — LeBron 2028 market",
      "url": "https://x.com/FlowPredict_io/status/2072101370237231385",
      "summary": "Social-market flow suggests attention to the contract, but it is not reliable evidence that LeBron will run or win."
    }
  ],
  "opposing_evidence": [
    {
      "source": "news",
      "title": "Vance says he believes AOC will be leading Democratic candidate in 2028 - CNN",
      "url": "https://news.google.com/rss/articles/CBMiaEFVX3lxTE1QNE5IMmxIcHRueVR4N1MtOXdnRXlOZVpyWkFxZTZXcmVVNUV1bTEwY2...
```

## 25. Will Bernie Sanders win the 2028 Democratic presidential nomination?

- Top market ID: `559679`
- Condition ID: `0x30cfb887558b20373a984da60c372fe5a90c0296aa6d8bb413a8aa7543846da2`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `59888 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/19dfe5bd-b71a-4103-8345-20ebb4c4f426.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559679`
- Selected condition: `0x30cfb887558b20373a984da60c372fe5a90c0296aa6d8bb413a8aa7543846da2`
- Selected question: Will Bernie Sanders win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Bernie Sanders, 2028 Democratic presidential nomination, Democratic primaries 2028, 2028 presidential election, Democratic nominee`
- Queries:
  - Bernie Sanders 2028 Democratic presidential nomination
  - 2028 Democratic presidential primary Bernie Sanders
  - Will Bernie Sanders run for president in 2028
  - 2028 Democratic nominee odds Bernie Sanders
  - Democratic presidential nomination 2028 candidates

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Bernie Sanders 2028 Democratic presidential nomination | 10 | 64 | news:ok(15), reddit:ok(20), truth_social:ok(25), x:ok(20) |
| 2028 Democratic presidential primary Bernie Sanders | 10 | 69 | news:ok(15), reddit:ok(20), truth_social:ok(25), x:ok(20) |
| Will Bernie Sanders run for president in 2028 | 10 | 73 | news:ok(15), reddit:ok(20), truth_social:ok(25), x:ok(20) |
| 2028 Democratic nominee odds Bernie Sanders | 10 | 44 | news:ok(15), reddit:ok(5), truth_social:ok(25), x:ok(3) |

### Evidence Quality
- Results: `40` total, `40` dated, `18` fresh within 7d, `19` recent within 30d, `10` older than 365d, `0` missing dates
- Time range: `2025-03-31T11:25:38+00:00` to `2026-07-02T16:46:00+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=3, market_data_or_odds=6, aggregator=3, social=20, unknown_or_secondary=8`
- Top publishers: `x.com=12, reddit.com=10, truthsocial.com=8, Federal News Network=4, MSN=2, DeFi Rate=1, Newsweek=1, The Guardian=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| x | ZOHAN MAMDANI🔴/Axios/  Scoop: Harris reaches out to Mamdani, pro-Palestinia | wire_or_major | 2026-07-02T16:46:00Z | 🔴WAR ON TERRORISM: HAMAS - KAMALA HARRIS - ZOHAN MAMDANI🔴/Axios/  Scoop: Harris reaches out to Mamdani, pro-Palestinia | https://x.com/javieryearson/status/2072723614219043006 |
| news | The Guardian | wire_or_major | 2026-06-29T14:47:00Z | Will the Mamdani effect make 2028 the year of the leftwing president? - The Guardian | https://news.google.com/rss/articles/CBMipAFBVV95cUxNU0ZvVFRhNXJHZ2E2ejVjaXpyLXJaSmJNaVVBejZzam16M2N0cGJQSVQyeEdBQ0NoeTBrMzhWNnpjVVUySW1PY0hJWDh4WDFsYVZJVFNrMHE1czZmWDRtZURNUndlamVRc0g4UHlBc0NZdER4dm1JX1NLb2NqcmhhdXJGSDVzT1RkV3VBUVNNT0NNeDFrdmhQTXhDQVVvS0U1Vi1nMg?oc=5 |
| news | Federal News Network | market_data_or_odds | 2026-06-30T07:00:00Z | Democratic Presidential Nominee Odds for 2028 - Federal News Network | https://news.google.com/rss/articles/CBMiiAFBVV95cUxPbUZ3RVgyVnY4eDhtVWZsUy1BU2QtTEE0U1FhZUFNaTBYOVpOSnN0LXpmYVFEODlXdF9lS2J0UWFmY1ZucWpveWJwSlhuNG1CZERsaVhYVUwwLWFrNlRHbzlZbGlsS19ya1J0eDJuVEhWalBEb0dxYi04NWpBYXVBekZWa25TU1dB?oc=5 |
| news | Federal News Network | market_data_or_odds | 2026-06-30T07:00:00Z | Democratic Presidential Nominee Odds for 2028 - Federal News Network | https://news.google.com/rss/articles/CBMiiAFBVV95cUxPbUZ3RVgyVnY4eDhtVWZsUy1BU2QtTEE0U1FhZUFNaTBYOVpOSnN0LXpmYVFEODlXdF9lS2J0UWFmY1ZucWpveWJwSlhuNG1CZERsaVhYVUwwLWFrNlRHbzlZbGlsS19ya1J0eDJuVEhWalBEb0dxYi04NWpBYXVBekZWa25TU1dB?oc=5 |
| news | Federal News Network | market_data_or_odds | 2026-06-30T07:00:00Z | Democratic Presidential Nominee Odds for 2028 - Federal News Network | https://news.google.com/rss/articles/CBMiiAFBVV95cUxPbUZ3RVgyVnY4eDhtVWZsUy1BU2QtTEE0U1FhZUFNaTBYOVpOSnN0LXpmYVFEODlXdF9lS2J0UWFmY1ZucWpveWJwSlhuNG1CZERsaVhYVUwwLWFrNlRHbzlZbGlsS19ya1J0eDJuVEhWalBEb0dxYi04NWpBYXVBekZWa25TU1dB?oc=5 |
| news | MSN | aggregator | 2026-06-29T18:57:15Z | Democrats face rising socialist surge ahead of 2028 primary - MSN | https://news.google.com/rss/articles/CBMi-wFBVV95cUxPYVcyRENqTUxIYjVJNlFsQ29keUlBbU5Na0NsSjQxalQ0bGZQZnJ5MC1rTGdOclFxWDdHVUdZYTJ3elRQVVFPUjZrWEVEamhVU0RCT1o4V0ZzWU5HSjJFcDEweXZLTnNYdE1TV1p0bDd3OWp6dWFCcmhpZVJWcFIzUnVLOUJWMGlPTkVXX1o2aUZuZDNEMjNqQ3IyNWlIaUppUFYtUURnUVJGS1U0ZndlLXpVV25kT0twOXlCN0ZiQUREUmc0TFNJOEoxRnVaLUFmZkRFdFRlTGhFZGpmaFJuYzhoOFZyNGF1eDFVbnZHWkxjci1KUjBuMVhybw?oc=5 |
| news | MSN | aggregator | 2026-06-29T18:57:15Z | Democrats face rising socialist surge ahead of 2028 primary - MSN | https://news.google.com/rss/articles/CBMi-wFBVV95cUxPYVcyRENqTUxIYjVJNlFsQ29keUlBbU5Na0NsSjQxalQ0bGZQZnJ5MC1rTGdOclFxWDdHVUdZYTJ3elRQVVFPUjZrWEVEamhVU0RCT1o4V0ZzWU5HSjJFcDEweXZLTnNYdE1TV1p0bDd3OWp6dWFCcmhpZVJWcFIzUnVLOUJWMGlPTkVXX1o2aUZuZDNEMjNqQ3IyNWlIaUppUFYtUURnUVJGS1U0ZndlLXpVV25kT0twOXlCN0ZiQUREUmc0TFNJOEoxRnVaLUFmZkRFdFRlTGhFZGpmaFJuYzhoOFZyNGF1eDFVbnZHWkxjci1KUjBuMVhybw?oc=5 |
| x | x.com | social | 2026-07-01T21:01:00Z | Global Impact from China invading Taiwan by end of 2026 masks its capacity to trigger global economic shocks and militar | https://x.com/OddsOfTomorrow/status/2072425367772475419 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0050`
- Confidence: `0.5500`
- Edge: `-0.0025`
- Reasoning: Bernie Sanders winning the 2028 Democratic nomination remains extremely unlikely given age, lack of clear evidence he is preparing to run, and stronger signals around other possible candidates such as Kamala Harris, Gavin Newsom, Pete Buttigieg, AOC, and others. Some recent coverage points to a leftward/progressive surge, but that does not specifically translate into Sanders becoming the nominee. The market price near 0.75% is already very low, and even if fair value is slightly lower, the NO side has essentially no conservative edge at 99.25%. No trade is appropriate for capital preservation.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.005,
  "market_probability": 0.0075,
  "edge": -0.0025,
  "confidence": 0.55,
  "reasoning": "Bernie Sanders winning the 2028 Democratic nomination remains extremely unlikely given age, lack of clear evidence he is preparing to run, and stronger signals around other possible candidates such as Kamala Harris, Gavin Newsom, Pete Buttigieg, AOC, and others. Some recent coverage points to a leftward/progressive surge, but that does not specifically translate into Sanders becoming the nominee. The market price near 0.75% is already very low, and even if fair value is slightly lower, the NO side has essentially no conservative edge at 99.25%. No trade is appropriate for capital preservation.",
  "timeline_summary": "Newest relevant evidence is pre-event speculation from late June/early July 2026 about progressive influence and Harris outreach ahead of 2028, not post-event or decisive evidence of Sanders running or gaining nomination traction. A June 2026 poll lists Sanders at 4.3%, but that is early-cycle name-recognition polling and not decisive.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Mostly early-cycle speculation, aggregators, social posts, and non-decisive polling; long time horizon before 2028 nomination.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Will the Mamdani effect make 2028 the year of the leftwing president?",
      "url": "https://news.google.com/rss/articles/CBMipAFBVV95cUxNU0ZvVFRhNXJHZ2E2ejVjaXpyLXJaSmJNaVVBejZzam16M2N0cGJQSVQyeEdBQ0NoeTBrMzhWNnpjVVUySW1PY0hJWDh4WDFsYVZJVFNrMHE1czZmWDRtZURNUndlamVRc0g4UHlBc0NZdER4dm1JX1NLb2NqcmhhdXJGSDVzT1RkV3VBUVNNT0NNeDFrdmhQTXhDQVVvS0U1Vi1nMg?oc=5",
      "summary": "Guardian coverage suggests growing leftwing/progressive energy ahead of 2028, which could modestly benefit candidates in Sanders' ideological lane."
    },
    {
      "source": "x",
      "title": "TPSI poll | 6/10 2028 Democratic presidential primary",
      ...
```

## 26. Will Chelsea Clinton win the 2028 Democratic presidential nomination?

- Top market ID: `559684`
- Condition ID: `0xf2e51acfbb6d0414dc2ace81b7dc2af7c165e443dcb91f6caa7aab6d6ab4f06d`
- YES/NO price: `0.0085` / `0.9915`
- Duration: `66795 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/e7acbc2e-d80a-403e-80ee-a5a6c827d1f0.json`

### Market Selection
- Selected ID: `559684`
- Selected condition: `0xf2e51acfbb6d0414dc2ace81b7dc2af7c165e443dcb91f6caa7aab6d6ab4f06d`
- Selected question: Will Chelsea Clinton win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Chelsea Clinton, 2028 Democratic presidential nomination, Democratic Party 2028 primary, 2028 U.S. presidential election, Democratic nominee`
- Queries:
  - Chelsea Clinton 2028 Democratic presidential nomination
  - Chelsea Clinton 2028 presidential campaign
  - 2028 Democratic primary candidates Chelsea Clinton
  - 2028 Democratic presidential nominee odds
  - Chelsea Clinton political ambitions 2028

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Chelsea Clinton 2028 Democratic presidential nomination | 10 | 43 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(5) |
| Chelsea Clinton 2028 presidential campaign | 10 | 38 | news:ok(15), reddit:ok(1), truth_social:ok(25), x:ok(1) |
| 2028 Democratic primary candidates Chelsea Clinton | 10 | 31 | news:ok(8), reddit:ok(0), truth_social:ok(25), x:timed_out(0) |
| 2028 Democratic presidential nominee odds | 10 | 46 | news:ok(15), reddit:ok(9), truth_social:ok(25), x:ok(4) |

### Evidence Quality
- Results: `40` total, `40` dated, `22` fresh within 7d, `31` recent within 30d, `2` older than 365d, `0` missing dates
- Time range: `2015-12-19T13:48:49+00:00` to `2026-07-02T18:20:51+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=1, market_data_or_odds=11, aggregator=6, social=3, unknown_or_secondary=19`
- Top publishers: `truthsocial.com=19, x.com=5, City & State New York=3, CryptoSlate=2, Illinois Contenders for the 2028 Democratic Nomination, Tilted by Bill Clinton’s Recent D=2, CNN=1, Covers.com=1, DeFi Rate=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-07-02T18:20:51Z | 2028 Democratic Presidential Primary: Latest Polls - The New York Times | https://news.google.com/rss/articles/CBMijwFBVV95cUxPSUg2TUVZbERhNXlwUVNleEdVNkg5Q1ZLeGlCdzFtREVyYk5LNTF1b3QyNmFkZ1hRVGttMWM0SGczeXFLRU5OMWFNZHU2eXNtdml4NzRza2Vtd1Q4YWw0aUlvOWdOdTJoalhyWmpPNm1ZOEhaRnVtaGlWclo2U3NleWxBVjJNY29ocHB5ZTJfWQ?oc=5 |
| x | x.com | market_data_or_odds | 2026-07-02T03:40:00Z | 2028 Democratic Presidential nominee odds:  🟦 Gavin Newsom: 22% 🟦 Jon Ossoff: 14% 🟦 Alexandria Ocasio-Cortez: 14% 🟦 | https://x.com/KalshiPolitics/status/2072525727883210981 |
| news | Federal News Network | market_data_or_odds | 2026-06-30T07:00:00Z | Democratic Presidential Nominee Odds for 2028 - Federal News Network | https://news.google.com/rss/articles/CBMiiAFBVV95cUxPbUZ3RVgyVnY4eDhtVWZsUy1BU2QtTEE0U1FhZUFNaTBYOVpOSnN0LXpmYVFEODlXdF9lS2J0UWFmY1ZucWpveWJwSlhuNG1CZERsaVhYVUwwLWFrNlRHbzlZbGlsS19ya1J0eDJuVEhWalBEb0dxYi04NWpBYXVBekZWa25TU1dB?oc=5 |
| x | x.com | market_data_or_odds | 2026-06-29T23:04:00Z | ALERT: CA Governor Gavin Newsom’s odds to be the 2028 Democratic presidential nominee has tanked to 12% following an inv | https://x.com/ExxAlerts/status/2071731461636444398 |
| news | CryptoSlate | market_data_or_odds | 2026-06-27T05:39:00Z | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| news | CryptoSlate | market_data_or_odds | 2026-06-27T05:39:00Z | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| news | The Holland Sentinel | aggregator | 2026-07-02T15:44:00Z | False report to CPS against Pete Buttigieg is unacceptable \| Opinion - The Holland Sentinel | https://news.google.com/rss/articles/CBMi3wFBVV95cUxOU3hHYUpEeWRESnc0XzZHNmlRVU1uQ1dRQ3MtZllxLWgtM295MGRqcU9ic3otZUpTZHduNzN5VmNwbzVJendJak55WFZESXRwN2F0ellMNi1zNHlkN2dZaHk2bHpKN1oyTzh6dzFxMk9Bb2NSZElDZEczNEMyV3VNcm41N1dVSXZuODVsdFdUX2hGRl8xVFdwMlRSaHNMRFpCcXp0dUEyU2FTVEpWdjRzTkNETDRBSXhmNDNxdDc3czNPbGlwWXZmSklHTmxpSjV2bXdQRWFqbEJBRmJQU0dr?oc=5 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-29T18:40:01Z | Today’s Historic Slaughter Decision by the Supreme Court is the Greatest Increase in Presidential Power in the last 100 ... | https://truthsocial.com/@realDonaldTrump/posts/116834854601794123 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0035`
- Confidence: `0.6000`
- Edge: `-0.0050`
- Reasoning: Chelsea Clinton is not appearing among the visible leading 2028 Democratic nomination contenders in the cited odds/polling signals, and there is no evidence here of a campaign, exploratory activity, elected office base, or meaningful polling support. However, the market already prices YES below 1%, so the estimated NO edge is only about 0.5 percentage points, far below the conservative trading threshold. Capital preservation favors no trade rather than paying 99.15c for a very small incremental edge.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.0035,
  "market_probability": 0.0085,
  "edge": -0.005,
  "confidence": 0.6,
  "reasoning": "Chelsea Clinton is not appearing among the visible leading 2028 Democratic nomination contenders in the cited odds/polling signals, and there is no evidence here of a campaign, exploratory activity, elected office base, or meaningful polling support. However, the market already prices YES below 1%, so the estimated NO edge is only about 0.5 percentage points, far below the conservative trading threshold. Capital preservation favors no trade rather than paying 99.15c for a very small incremental edge.",
  "timeline_summary": "Newest relevant evidence is pre-event polling/odds coverage from late June to July 2, 2026. It shows leading contenders such as Gavin Newsom, Jon Ossoff, AOC, Kamala Harris, Pete Buttigieg, and others, with no decisive indication that Chelsea Clinton is a serious contender. No post-resolution event exists because the 2028 nomination has not occurred.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Mostly odds roundups, aggregators, and social-market summaries; no official candidate filings or decisive high-quality reporting about Chelsea Clinton specifically.",
  "supporting_evidence": [
    {
      "source": "x",
      "title": "KalshiPolitics: 2028 Democratic Presidential nominee odds",
      "url": "https://x.com/KalshiPolitics/status/2072525727883210981",
      "summary": "Lists leading Democratic nomination contenders and says all others are under 3%; Chelsea Clinton is not listed among notable candidates."
    },
    {
      "source": "news",
      "title": "2028 Democratic Presidential Primary: Latest Polls - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMijwFBVV95cUxPSUg2TUVZbERhNXlwUVNleEdVNkg5Q1ZLeGlCdzFtREVyYk5LNTF1b3QyNmFkZ1hRVGttMWM0SGczeXFLRU5OMWFNZHU2eXNtdml4NzRza2Vtd1Q4YWw0aUlvOWdOdTJoalhyWmpPNm1ZOEhaRnVtaGlWclo2U3NleWxBVjJNY29ocHB5ZTJfWQ?oc=5",
      "sum...
```

## 27. Will Andrew Yang win the 2028 Democratic presidential nomination?

- Top market ID: `559688`
- Condition ID: `0x450810ae738a0ff820d3248f2b24937f63fb8c8cf422ed2a915125adb4d9d3c8`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `109553 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/17ce805d-c3d0-4ad7-ac67-d9ea7a776d8a.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559688`
- Selected condition: `0x450810ae738a0ff820d3248f2b24937f63fb8c8cf422ed2a915125adb4d9d3c8`
- Selected question: Will Andrew Yang win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Andrew Yang, 2028 Democratic presidential nomination, Democratic Party 2028 primary, 2028 US presidential election, Democratic nominee`
- Queries:
  - Andrew Yang 2028 Democratic presidential nomination
  - Andrew Yang 2028 presidential campaign Democratic primary
  - 2028 Democratic presidential nomination candidates Andrew Yang
  - Andrew Yang odds 2028 Democratic nominee
  - Democratic Party 2028 primary candidates

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Andrew Yang 2028 Democratic presidential nomination | 10 | 42 | news:ok(15), reddit:ok(4), truth_social:ok(25), x:timed_out(0) |
| Andrew Yang 2028 presidential campaign Democratic primary | 10 | 43 | news:ok(15), reddit:ok(4), truth_social:ok(25), x:timed_out(0) |
| 2028 Democratic presidential nomination candidates Andrew Yang | 10 | 38 | news:ok(15), reddit:ok(1), truth_social:ok(25), x:timed_out(0) |
| Andrew Yang odds 2028 Democratic nominee | 10 | 34 | news:ok(13), reddit:ok(0), truth_social:ok(25), x:timed_out(0) |

### Evidence Quality
- Results: `40` total, `40` dated, `27` fresh within 7d, `27` recent within 30d, `5` older than 365d, `0` missing dates
- Time range: `2023-07-23T16:58:59+00:00` to `2026-07-01T23:53:49+00:00`
- Best source tier: `market_data_or_odds`
- Source tiers: `market_data_or_odds=4, aggregator=10, social=1, unknown_or_secondary=25`
- Top publishers: `truthsocial.com=25, ABC7 Bay Area=4, CryptoSlate=2, Independent Voter News=2, Newsweek=2, The Times=2, Covers.com=1, DeFi Rate=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | CryptoSlate | market_data_or_odds | 2026-06-27T05:39:00Z | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| news | CryptoSlate | market_data_or_odds | 2026-06-27T05:39:00Z | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T01:26:01Z | I am pleased to announce the nomination of Jason Manion to the United States Sentencing Commission. Jason is General Cou... | https://truthsocial.com/@realDonaldTrump/posts/116836451044750555 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T01:24:14Z | I am pleased to announce the nomination of Judge John Cronan to the United States Sentencing Commission. Judge Cronan is... | https://truthsocial.com/@realDonaldTrump/posts/116836444022478348 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T01:23:35Z | I am pleased to announce the nomination of Justice Gregory Cook to serve as a Judge on the U.S. District Court for the N... | https://truthsocial.com/@realDonaldTrump/posts/116836441513735171 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T01:22:43Z | I am pleased to announce the nomination of Anna St. John to serve as a Judge on the U.S. Court of Appeals for the Fifth ... | https://truthsocial.com/@realDonaldTrump/posts/116836438077978555 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-29T18:40:01Z | Today’s Historic Slaughter Decision by the Supreme Court is the Greatest Increase in Presidential Power in the last 100 ... | https://truthsocial.com/@realDonaldTrump/posts/116834854601794123 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-29T15:24:48Z | To show the importance of the Slaughter Case, 90 years of precedent has been COMPLETELY AND UNEQUIVOCALLY OVERRULED, gre... | https://truthsocial.com/@realDonaldTrump/posts/116834086981971752 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0030`
- Confidence: `0.5500`
- Edge: `-0.0035`
- Reasoning: Andrew Yang remains an extremely long-shot candidate for the 2028 Democratic nomination. The available evidence shows media appearances and commentary about Democrats, AI, and 2028, but no high-quality evidence that he is building a serious Democratic primary campaign, gaining institutional support, or polling competitively. The market price of 0.65% is already in deep long-shot territory, and even if fair value is somewhat lower, the NO edge is far too small for a conservative trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.003,
  "market_probability": 0.0065,
  "edge": -0.0035,
  "confidence": 0.55,
  "reasoning": "Andrew Yang remains an extremely long-shot candidate for the 2028 Democratic nomination. The available evidence shows media appearances and commentary about Democrats, AI, and 2028, but no high-quality evidence that he is building a serious Democratic primary campaign, gaining institutional support, or polling competitively. The market price of 0.65% is already in deep long-shot territory, and even if fair value is somewhat lower, the NO edge is far too small for a conservative trade.",
  "timeline_summary": "Newest relevant item is a June 2026 odds/prediction-market roundup, which is pre-event market commentary rather than decisive evidence. Older 2025-2026 articles show Yang discussing Democrats and 2028-related issues, but none establish a serious nomination path or post-event resolution.",
  "source_quality": "weak",
  "confidence_cap_reason": "Evidence is mostly aggregators, odds roundups, and secondary/social sources; no decisive official or high-quality reporting on candidacy status or nomination viability.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate",
      "url": "https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5",
      "summary": "Recent prediction-market/odds article confirms the topic is being priced, but it is not decisive evidence of Yang's actual nomination prospects."
    },
    {
      "source": "news",
      "title": "Andrew Yang launches mobile network to combat phone addiction, talks shutdown and 2028 Democratic primary - ABC7 Bay Area",
      "url": "https://news.google.com/rss/articles/CBMizgFBVV95cUxQVVhxY19EWmRmc3V0alFLUm9a...
```

## 28. Will Byron Donalds win the 2028 Republican presidential nomination?

- Top market ID: `561986`
- Condition ID: `0xd1747284d6048b2a3dcfbee489db405f36de18f9590197dd0e5c9f0c246bf050`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `70188 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/1cf7897a-213b-40b0-a2dc-71226d3240ab.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561986`
- Selected condition: `0xd1747284d6048b2a3dcfbee489db405f36de18f9590197dd0e5c9f0c246bf050`
- Selected question: Will Byron Donalds win the 2028 Republican presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Byron Donalds, 2028 Republican presidential nomination, GOP 2028 primary, Republican nominee 2028, US presidential election 2028`
- Queries:
  - Byron Donalds 2028 Republican presidential nomination
  - Byron Donalds 2028 GOP primary odds
  - 2028 Republican presidential nominee Byron Donalds
  - Byron Donalds presidential campaign 2028
  - Republican presidential nomination 2028 candidates Donalds

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Byron Donalds 2028 Republican presidential nomination | 10 | 47 | news:ok(15), reddit:ok(2), truth_social:ok(25), x:ok(6) |
| Byron Donalds 2028 GOP primary odds | 10 | 41 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(1) |
| 2028 Republican presidential nominee Byron Donalds | 10 | 46 | news:ok(15), reddit:ok(4), truth_social:ok(25), x:ok(4) |
| Byron Donalds presidential campaign 2028 | 10 | 39 | news:ok(15), reddit:ok(5), truth_social:ok(25), x:timed_out(0) |

### Evidence Quality
- Results: `40` total, `40` dated, `24` fresh within 7d, `31` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-01-27T10:27:00+00:00` to `2026-07-02T17:48:58+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=4, market_data_or_odds=1, aggregator=9, social=4, unknown_or_secondary=22`
- Top publishers: `truthsocial.com=22, The Miami Times=5, x.com=4, Florida Politics=3, The New York Times=3, FOX 35 Orlando=1, The Washington Post=1, TiffinOhio.net=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-07-02T17:32:40Z | Florida Governor Election 2026: Latest Polls - The New York Times | https://news.google.com/rss/articles/CBMiiwFBVV95cUxQZ2Q0OXBaQUFqbzFPOEJlazhPUVh6aU81RFlRM21VX2wyQ3ZkMzFKRkxjOG02VUs4R2x3WFNBc2daOFQ2bzNNM016QlVOTk8wWFFPQk9fbG9LcnZ4eUk2U2RkTEZYLVhqeUFXMFpJUFdYeDdZMWs1VkRycWc0Sk04R3RZTDZNcHNmRWh3?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-02T17:32:40Z | Florida Governor Election 2026: Latest Polls - The New York Times | https://news.google.com/rss/articles/CBMiiwFBVV95cUxQZ2Q0OXBaQUFqbzFPOEJlazhPUVh6aU81RFlRM21VX2wyQ3ZkMzFKRkxjOG02VUs4R2x3WFNBc2daOFQ2bzNNM016QlVOTk8wWFFPQk9fbG9LcnZ4eUk2U2RkTEZYLVhqeUFXMFpJUFdYeDdZMWs1VkRycWc0Sk04R3RZTDZNcHNmRWh3?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-02T17:32:40Z | Florida Governor Election 2026: Latest Polls - The New York Times | https://news.google.com/rss/articles/CBMiiwFBVV95cUxQZ2Q0OXBaQUFqbzFPOEJlazhPUVh6aU81RFlRM21VX2wyQ3ZkMzFKRkxjOG02VUs4R2x3WFNBc2daOFQ2bzNNM016QlVOTk8wWFFPQk9fbG9LcnZ4eUk2U2RkTEZYLVhqeUFXMFpJUFdYeDdZMWs1VkRycWc0Sk04R3RZTDZNcHNmRWh3?oc=5 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-01T16:56:26Z | How the Republican Senate is not firing the Parliamentarian, who was appointed by Radical Left Senator Harry Reid, and B... | https://truthsocial.com/@realDonaldTrump/posts/116845771905594037 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-01T16:56:26Z | How the Republican Senate is not firing the Parliamentarian, who was appointed by Radical Left Senator Harry Reid, and B... | https://truthsocial.com/@realDonaldTrump/posts/116845771905594037 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T21:39:02Z | BIG NEWS! For the first time ever, the Republican Party will hold a MIDTERM CONVENTION. It will be in Dallas, Texas — On... | https://truthsocial.com/@realDonaldTrump/posts/116841220861327348 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T21:39:02Z | BIG NEWS! For the first time ever, the Republican Party will hold a MIDTERM CONVENTION. It will be in Dallas, Texas — On... | https://truthsocial.com/@realDonaldTrump/posts/116841220861327348 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T19:30:20Z | “FREE TINA!” became the rallying cry of the Republican Party over the past two years. Tina Peters just came to the White... | https://truthsocial.com/@realDonaldTrump/posts/116840714775652406 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0065`
- Confidence: `0.5500`
- Edge: `-0.0010`
- Reasoning: Byron Donalds remains a very low-probability 2028 GOP nominee. The most relevant evidence suggests he is focused on the 2026 Florida governor race and has recently said he has no interest in returning to D.C., which weakens the case that he is actively positioning for 2028. His strong Florida GOP primary polling could raise his future national profile if he wins governor, but that is still indirect and far from decisive. The market price near 0.75% is already close to a conservative estimate, leaving no capital-preserving edge.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.0065,
  "market_probability": 0.0075,
  "edge": -0.001,
  "confidence": 0.55,
  "reasoning": "Byron Donalds remains a very low-probability 2028 GOP nominee. The most relevant evidence suggests he is focused on the 2026 Florida governor race and has recently said he has no interest in returning to D.C., which weakens the case that he is actively positioning for 2028. His strong Florida GOP primary polling could raise his future national profile if he wins governor, but that is still indirect and far from decisive. The market price near 0.75% is already close to a conservative estimate, leaving no capital-preserving edge.",
  "timeline_summary": "Newest relevant evidence is pre-event: June 2026 reports show Donalds leading the Florida GOP gubernatorial primary and also saying he has no current interest in a presidential run or return to D.C. No post-event nomination evidence exists because the 2028 GOP nomination is far in the future.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Mostly aggregator/secondary sources and a long-dated, highly uncertain political event; no decisive official campaign evidence.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "AIF poll shows Byron Donalds leading GOP Primary by 46 points - Florida Politics",
      "url": "https://news.google.com/rss/articles/CBMiqgFBVV95cUxPRzAzSG9UNGtiNnVETDdza3U0Wi15NnFXbEtpREhhWkY5bzJkblJkZWZ2UExrR05QSXVydmM0YXJqUWNYNTZmUTd5WmNvR1BZdHNYZlZVLTc5cUk0SWR2MzZNM1lHOHlJYnhZVlJyX25YcnZjV18wMmJUemw5dndzSFA2WVRmZmxWejVVdFBSNnpRT2ZkVU4zaVlHYWlyRTY2eGJFaWdEQmE2QQ?oc=5",
      "summary": "Donalds reportedly holds a large lead in the 2026 Florida GOP gubernatorial primary, which could increase his national profile if he becomes governor."
    },
    {
      "source": "news",
      "title": "Byron Donalds for President? ‘Timing’ is everything - Florida Politics",
      "url": "https://news.google.com/rss/articles/CBMigAFBVV95cUxQdEVhb3h...
```

## 29. Will Hunter Biden win the 2028 Democratic presidential nomination?

- Top market ID: `559682`
- Condition ID: `0x1945a8b23e313ed7423b6b6fd556f9ab5578900376b565a61dc480a5f4f35d21`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `65875 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/ad4542a3-b2d6-4711-aad7-a96af279d820.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559682`
- Selected condition: `0x1945a8b23e313ed7423b6b6fd556f9ab5578900376b565a61dc480a5f4f35d21`
- Selected question: Will Hunter Biden win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Hunter Biden, 2028 Democratic presidential nomination, 2028 Democratic primaries, Democratic Party nominee 2028, Hunter Biden presidential campaign`
- Queries:
  - Hunter Biden 2028 Democratic presidential nomination
  - Hunter Biden 2028 presidential campaign
  - 2028 Democratic presidential primary candidates Hunter Biden
  - Democratic Party 2028 nominee odds Hunter Biden
  - Will Hunter Biden run for president in 2028

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Hunter Biden 2028 Democratic presidential nomination | 10 | 54 | news:ok(25), reddit:ok(2), truth_social:ok(25), x:ok(6) |
| Hunter Biden 2028 presidential campaign | 10 | 72 | news:ok(15), reddit:ok(18), truth_social:ok(25), x:ok(20) |
| 2028 Democratic presidential primary candidates Hunter Biden | 10 | 40 | news:ok(15), reddit:ok(1), truth_social:ok(25), x:ok(1) |
| Democratic Party 2028 nominee odds Hunter Biden | 10 | 37 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(1) |

### Evidence Quality
- Results: `40` total, `40` dated, `14` fresh within 7d, `36` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2025-08-25T07:00:00+00:00` to `2026-07-02T17:48:58+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=1, market_data_or_odds=6, aggregator=12, social=9, unknown_or_secondary=12`
- Top publishers: `truthsocial.com=12, x.com=12, New York Post=2, Newsweek=2, The Telegraph=2, Audacy=1, Axios=1, CryptoSlate=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | CryptoSlate | market_data_or_odds | 2026-06-27T05:39:00Z | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| news | finance.biggo.com | aggregator | 2026-06-29T18:09:00Z | Nate Silver: Democrats at 85-90% to Flip the House in 2026, Newsom's 2028 Bid Already Fading - finance.biggo.com | https://news.google.com/rss/articles/CBMiW0FVX3lxTE1TT05uVWozUUVqcmc2b1g5eVFmRlNpZ2lPdHhwamx6ZS1xaEV0a0ZERWxMZmFPQlZEVHlWNXl4NUJtekZ2MGdjUXRWeFk4MG9HMHZPdG1MMzVnbFU?oc=5 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-02T17:48:58Z | Today I am declaring a National Scallops Day to celebrate an action taken by the National Oceanic and Atmospheric Admini... | https://truthsocial.com/@realDonaldTrump/posts/116851640807022172 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-02T17:48:58Z | Today I am declaring a National Scallops Day to celebrate an action taken by the National Oceanic and Atmospheric Admini... | https://truthsocial.com/@realDonaldTrump/posts/116851640807022172 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-02T17:48:58Z | Today I am declaring a National Scallops Day to celebrate an action taken by the National Oceanic and Atmospheric Admini... | https://truthsocial.com/@realDonaldTrump/posts/116851640807022172 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-02T00:51:13Z | This was a typical day on the Border under the Sleepy Joe Biden Administration with “Border Czar” Kamala Harris! | https://truthsocial.com/@realDonaldTrump/posts/116847638833780246 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-02T00:51:13Z | This was a typical day on the Border under the Sleepy Joe Biden Administration with “Border Czar” Kamala Harris! | https://truthsocial.com/@realDonaldTrump/posts/116847638833780246 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-02T00:51:13Z | This was a typical day on the Border under the Sleepy Joe Biden Administration with “Border Czar” Kamala Harris! | https://truthsocial.com/@realDonaldTrump/posts/116847638833780246 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0015`
- Confidence: `0.5800`
- Edge: `-0.0050`
- Reasoning: Hunter Biden winning the 2028 Democratic presidential nomination remains an extremely remote outcome. The available evidence is mostly low-quality speculation, jokes, social-media chatter, and aggregator coverage around comments about a possible 2028 role, often framed as vice president or as a Trump talking point rather than a real nomination campaign. There is no high-quality evidence of an official campaign, donor network, polling strength, endorsements, or party support. However, the NO price is already 0.9935, so even assigning a very low YES probability leaves only about a 0.5 percentage point edge for NO, far below the required conservative trading threshold. Capital preservation favors no trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.0015,
  "market_probability": 0.0065,
  "edge": 0.005,
  "confidence": 0.58,
  "reasoning": "Hunter Biden winning the 2028 Democratic presidential nomination remains an extremely remote outcome. The available evidence is mostly low-quality speculation, jokes, social-media chatter, and aggregator coverage around comments about a possible 2028 role, often framed as vice president or as a Trump talking point rather than a real nomination campaign. There is no high-quality evidence of an official campaign, donor network, polling strength, endorsements, or party support. However, the NO price is already 0.9935, so even assigning a very low YES probability leaves only about a 0.5 percentage point edge for NO, far below the required conservative trading threshold. Capital preservation favors no trade.",
  "timeline_summary": "Newest relevant evidence is pre-event speculation from June 2026, including reports that Hunter Biden hinted or joked about a 2028 role and Trump commenting that he could do well. No post-event or decisive evidence exists because the 2028 Democratic nomination has not occurred. The strongest timeline read is that this remains a far-future, unserious/speculative candidacy signal rather than an active nomination bid.",
  "source_quality": "weak",
  "confidence_cap_reason": "Evidence is mostly aggregators, social media, and secondary commentary; no official campaign or high-quality decisive reporting, so confidence is capped at 0.60.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Hunter Biden hints at 2028 presidential run - The Telegraph",
      "url": "https://news.google.com/rss/articles/CBMilgFBVV95cUxPejZsZnpua09YY201cEEta3c0Mjl2aUxQTVl6d01EWlAzcFhfekxXQXFFWlExUDBhN0VaS0dWRE41RW80MGxUZ0RQekQ0eVpERXNHUGpjNWEtOXEweE40anVUSVhzYVZkX1lTbDVNMHVocENKQ1Vyb2szS1FhRjZkb0RycV9MNlNSM2ZZUnVNcnhVZVJIelE?oc=5",
      "summary": "Aggregator-discovered report says Hunter Biden hinted at a possi...
```

## 30. Will Hillary Clinton win the 2028 Democratic presidential nomination?

- Top market ID: `559677`
- Condition ID: `0x663b88d3a8f2341bb8d878709dc78632bcaf7512e577bd15521e5d8ed933efbc`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `62176 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/fb84e2cf-903a-4b75-810f-71c8579c18f7.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559677`
- Selected condition: `0x663b88d3a8f2341bb8d878709dc78632bcaf7512e577bd15521e5d8ed933efbc`
- Selected question: Will Hillary Clinton win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Hillary Clinton, 2028 Democratic presidential nomination, Democratic Party 2028 primary, 2028 US presidential election, Democratic nominee 2028`
- Queries:
  - Hillary Clinton 2028 Democratic presidential nomination
  - Will Hillary Clinton run in 2028 Democratic primary
  - 2028 Democratic presidential nominee Hillary Clinton odds
  - Democratic Party 2028 primary candidates Hillary Clinton
  - 2028 US presidential election Democratic nominee prediction market

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Hillary Clinton 2028 Democratic presidential nomination | 10 | 74 | news:ok(15), reddit:ok(20), truth_social:ok(25), x:ok(17) |
| Will Hillary Clinton run in 2028 Democratic primary | 10 | 67 | news:ok(15), reddit:ok(20), truth_social:ok(25), x:ok(16) |
| 2028 Democratic presidential nominee Hillary Clinton odds | 10 | 42 | news:ok(15), reddit:ok(3), truth_social:ok(25), x:ok(3) |
| Democratic Party 2028 primary candidates Hillary Clinton | 10 | 70 | news:ok(25), reddit:ok(20), truth_social:ok(25), x:ok(10) |

### Evidence Quality
- Results: `40` total, `40` dated, `24` fresh within 7d, `24` recent within 30d, `13` older than 365d, `0` missing dates
- Time range: `2021-06-17T20:29:00+00:00` to `2026-07-02T18:20:51+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=4, market_data_or_odds=6, aggregator=2, social=15, unknown_or_secondary=13`
- Top publishers: `truthsocial.com=13, reddit.com=12, Federal News Network=5, The New York Times=4, x.com=4, MSN=2`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-07-02T18:20:51Z | 2028 Democratic Presidential Primary: Latest Polls - The New York Times | https://news.google.com/rss/articles/CBMijwFBVV95cUxPSUg2TUVZbERhNXlwUVNleEdVNkg5Q1ZLeGlCdzFtREVyYk5LNTF1b3QyNmFkZ1hRVGttMWM0SGczeXFLRU5OMWFNZHU2eXNtdml4NzRza2Vtd1Q4YWw0aUlvOWdOdTJoalhyWmpPNm1ZOEhaRnVtaGlWclo2U3NleWxBVjJNY29ocHB5ZTJfWQ?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-02T18:20:51Z | 2028 Democratic Presidential Primary: Latest Polls - The New York Times | https://news.google.com/rss/articles/CBMijwFBVV95cUxPSUg2TUVZbERhNXlwUVNleEdVNkg5Q1ZLeGlCdzFtREVyYk5LNTF1b3QyNmFkZ1hRVGttMWM0SGczeXFLRU5OMWFNZHU2eXNtdml4NzRza2Vtd1Q4YWw0aUlvOWdOdTJoalhyWmpPNm1ZOEhaRnVtaGlWclo2U3NleWxBVjJNY29ocHB5ZTJfWQ?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-02T18:20:51Z | 2028 Democratic Presidential Primary: Latest Polls - The New York Times | https://news.google.com/rss/articles/CBMijwFBVV95cUxPSUg2TUVZbERhNXlwUVNleEdVNkg5Q1ZLeGlCdzFtREVyYk5LNTF1b3QyNmFkZ1hRVGttMWM0SGczeXFLRU5OMWFNZHU2eXNtdml4NzRza2Vtd1Q4YWw0aUlvOWdOdTJoalhyWmpPNm1ZOEhaRnVtaGlWclo2U3NleWxBVjJNY29ocHB5ZTJfWQ?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-02T18:20:51Z | 2028 Democratic Presidential Primary: Latest Polls - The New York Times | https://news.google.com/rss/articles/CBMijwFBVV95cUxPSUg2TUVZbERhNXlwUVNleEdVNkg5Q1ZLeGlCdzFtREVyYk5LNTF1b3QyNmFkZ1hRVGttMWM0SGczeXFLRU5OMWFNZHU2eXNtdml4NzRza2Vtd1Q4YWw0aUlvOWdOdTJoalhyWmpPNm1ZOEhaRnVtaGlWclo2U3NleWxBVjJNY29ocHB5ZTJfWQ?oc=5 |
| news | Federal News Network | market_data_or_odds | 2026-06-30T07:00:00Z | Democratic Presidential Nominee Odds for 2028 - Federal News Network | https://news.google.com/rss/articles/CBMiiAFBVV95cUxPbUZ3RVgyVnY4eDhtVWZsUy1BU2QtTEE0U1FhZUFNaTBYOVpOSnN0LXpmYVFEODlXdF9lS2J0UWFmY1ZucWpveWJwSlhuNG1CZERsaVhYVUwwLWFrNlRHbzlZbGlsS19ya1J0eDJuVEhWalBEb0dxYi04NWpBYXVBekZWa25TU1dB?oc=5 |
| news | Federal News Network | market_data_or_odds | 2026-06-30T07:00:00Z | Democratic Presidential Nominee Odds for 2028 - Federal News Network | https://news.google.com/rss/articles/CBMiiAFBVV95cUxPbUZ3RVgyVnY4eDhtVWZsUy1BU2QtTEE0U1FhZUFNaTBYOVpOSnN0LXpmYVFEODlXdF9lS2J0UWFmY1ZucWpveWJwSlhuNG1CZERsaVhYVUwwLWFrNlRHbzlZbGlsS19ya1J0eDJuVEhWalBEb0dxYi04NWpBYXVBekZWa25TU1dB?oc=5 |
| news | Federal News Network | market_data_or_odds | 2026-06-30T07:00:00Z | Democratic Presidential Nominee Odds for 2028 - Federal News Network | https://news.google.com/rss/articles/CBMiiAFBVV95cUxPbUZ3RVgyVnY4eDhtVWZsUy1BU2QtTEE0U1FhZUFNaTBYOVpOSnN0LXpmYVFEODlXdF9lS2J0UWFmY1ZucWpveWJwSlhuNG1CZERsaVhYVUwwLWFrNlRHbzlZbGlsS19ya1J0eDJuVEhWalBEb0dxYi04NWpBYXVBekZWa25TU1dB?oc=5 |
| news | Federal News Network | market_data_or_odds | 2026-06-30T07:00:00Z | Democratic Presidential Nominee Odds for 2028 - Federal News Network | https://news.google.com/rss/articles/CBMiiAFBVV95cUxPbUZ3RVgyVnY4eDhtVWZsUy1BU2QtTEE0U1FhZUFNaTBYOVpOSnN0LXpmYVFEODlXdF9lS2J0UWFmY1ZucWpveWJwSlhuNG1CZERsaVhYVUwwLWFrNlRHbzlZbGlsS19ya1J0eDJuVEhWalBEb0dxYi04NWpBYXVBekZWa25TU1dB?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0050`
- Confidence: `0.5800`
- Edge: `-0.0025`
- Reasoning: Hillary Clinton appears to be an extremely unlikely 2028 Democratic nominee: there is no high-quality evidence of an active campaign, current discussion of the 2028 field centers on other Democrats, and older market/odds references place her below 1%. However, the market already prices YES at only 0.75%, leaving no meaningful conservative edge. NO is also too expensive at 99.25%, since even a very low estimated YES probability does not create the required 8-point edge. Capital preservation favors no trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.005,
  "market_probability": 0.0075,
  "edge": -0.0025,
  "confidence": 0.58,
  "reasoning": "Hillary Clinton appears to be an extremely unlikely 2028 Democratic nominee: there is no high-quality evidence of an active campaign, current discussion of the 2028 field centers on other Democrats, and older market/odds references place her below 1%. However, the market already prices YES at only 0.75%, leaving no meaningful conservative edge. NO is also too expensive at 99.25%, since even a very low estimated YES probability does not create the required 8-point edge. Capital preservation favors no trade.",
  "timeline_summary": "Newest relevant evidence is pre-event: a July 2026 NYT item on latest 2028 Democratic primary polls and late-June odds/field coverage, but the provided snippets do not show Clinton gaining traction or entering the race. No post-event or resolution evidence exists because the 2028 nomination has not occurred.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Evidence is mostly snippets, aggregators, odds roundups, and social posts; no official candidate status or detailed polling data is provided.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "2028 Democratic Presidential Primary: Latest Polls - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMijwFBVV95cUxPSUg2TUVZbERhNXlwUVNleEdVNkg5Q1ZLeGlCdzFtREVyYk5LNTF1b3QyNmFkZ1hRVGttMWM0SGczeXFLRU5OMWFNZHU2eXNtdml4NzRza2Vtd1Q4YWw0aUlvOWdOdTJoalhyWmpPNm1ZOEhaRnVtaGlWclo2U3NleWxBVjJNY29ocHB5ZTJfWQ?oc=5",
      "summary": "Recent major-source polling coverage of the 2028 Democratic primary; the snippet provides no indication that Clinton is a leading contender."
    },
    {
      "source": "news",
      "title": "Democratic Presidential Nominee Odds for 2028 - Federal News Network",
      "url": "https://news.google.com/rss/articles/CBMiiAFBVV95cUxPbUZ3RVgyVnY4eDhtVWZsUy1BU2QtTEE0U1FhZUFNaTBYOVpOSnN0LXpm...
```

## 31. Will LeBron James win the 2028 Democratic presidential nomination?

- Top market ID: `559681`
- Condition ID: `0x8b203037c7c0e21b500314f8398d2a8ea294b7ce1f4f9185f426425a3505bc45`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `65637 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/0e02ccd2-5f2c-4d32-8de0-5306d1d01b2e.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559681`
- Selected condition: `0x8b203037c7c0e21b500314f8398d2a8ea294b7ce1f4f9185f426425a3505bc45`
- Selected question: Will LeBron James win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `LeBron James, 2028 Democratic presidential nomination, 2028 Democratic nominee, Democratic Party presidential primaries, 2028 US presidential election`
- Queries:
  - LeBron James 2028 Democratic presidential nomination
  - LeBron James 2028 president Democrat
  - 2028 Democratic presidential nominee LeBron James
  - LeBron James political ambitions 2028 election
  - 2028 Democratic primary candidates LeBron James

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| LeBron James 2028 Democratic presidential nomination | 10 | 48 | news:ok(15), reddit:ok(6), truth_social:ok(25), x:ok(4) |
| LeBron James 2028 president Democrat | 10 | 45 | news:ok(15), reddit:ok(5), truth_social:ok(25), x:timed_out(0) |
| 2028 Democratic presidential nominee LeBron James | 10 | 44 | news:ok(15), reddit:ok(7), truth_social:ok(25), x:timed_out(0) |
| LeBron James political ambitions 2028 election | 10 | 35 | news:ok(9), reddit:ok(2), truth_social:ok(25), x:ok(1) |

### Evidence Quality
- Results: `40` total, `40` dated, `28` fresh within 7d, `30` recent within 30d, `5` older than 365d, `0` missing dates
- Time range: `2024-11-01T07:00:00+00:00` to `2026-07-02T13:23:28+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=1, market_data_or_odds=6, aggregator=5, social=4, unknown_or_secondary=24`
- Top publishers: `truthsocial.com=25, reddit.com=4, CNN=3, x.com=3, Covers.com=2, Coinbase=1, DeFi Rate=1, Yahoo=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| truth_social | truthsocial.com | wire_or_major | 2026-06-28T03:51:54Z | Treasury Secretary vows law-breaking leftist nonprofits to face prosecution, asset seizures: https:// justthenews.com/ac... | https://truthsocial.com/@realDonaldTrump/posts/116825700077983923 |
| news | CNN | aggregator | 2026-06-30T22:24:16Z | Vance says he believes AOC will be leading Democratic candidate in 2028 - CNN | https://news.google.com/rss/articles/CBMiaEFVX3lxTE1QNE5IMmxIcHRueVR4N1MtOXdnRXlOZVpyWkFxZTZXcmVVNUV1bTEwY2x6Q0FCYThDVjJYV21LbnpuRjJJMFB5VHZqc1FhdVdkUkhLQVZoSkctVUtFb2YxQU1wcWVxWWNT?oc=5 |
| news | CNN | aggregator | 2026-06-30T22:24:16Z | Vance says he believes AOC will be leading Democratic candidate in 2028 - CNN | https://news.google.com/rss/articles/CBMiaEFVX3lxTE1QNE5IMmxIcHRueVR4N1MtOXdnRXlOZVpyWkFxZTZXcmVVNUV1bTEwY2x6Q0FCYThDVjJYV21LbnpuRjJJMFB5VHZqc1FhdVdkUkhLQVZoSkctVUtFb2YxQU1wcWVxWWNT?oc=5 |
| news | CNN | aggregator | 2026-06-30T22:24:16Z | Vance says he believes AOC will be leading Democratic candidate in 2028 - CNN | https://news.google.com/rss/articles/CBMiaEFVX3lxTE1QNE5IMmxIcHRueVR4N1MtOXdnRXlOZVpyWkFxZTZXcmVVNUV1bTEwY2x6Q0FCYThDVjJYV21LbnpuRjJJMFB5VHZqc1FhdVdkUkhLQVZoSkctVUtFb2YxQU1wcWVxWWNT?oc=5 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-02T13:23:28Z | How about this? Micron, a GREAT American Company, announced that they are putting in 250 Million Dollars into the Trump ... | https://truthsocial.com/@realDonaldTrump/posts/116850596821921968 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-02T12:02:47Z | The United States spends more money on NATO than any other country, by far, to protect them, without getting any benefit... | https://truthsocial.com/@realDonaldTrump/posts/116850279579552155 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-02T00:57:11Z | Breitbart's @jonkahnmusic wrote the #1 song, "Fighter,” and now he and Michael Farren have an incredible new song for Am... | https://truthsocial.com/@realDonaldTrump/posts/116847662330084420 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-01T16:56:26Z | How the Republican Senate is not firing the Parliamentarian, who was appointed by Radical Left Senator Harry Reid, and B... | https://truthsocial.com/@realDonaldTrump/posts/116845771905594037 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0020`
- Confidence: `0.5800`
- Edge: `-0.0055`
- Reasoning: LeBron James has no cited evidence of running for president or organizing for the 2028 Democratic nomination. The only somewhat relevant item is speculative commentary that AOC may be a leading Democratic candidate, which indirectly supports the view that serious Democratic contenders are political figures rather than LeBron. However, the market already prices YES at only 0.75%, so even a very low estimate does not create the required conservative edge for buying NO. Source quality is weak and mostly irrelevant, so capital preservation favors no trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.002,
  "market_probability": 0.0075,
  "edge": -0.0055,
  "confidence": 0.58,
  "reasoning": "LeBron James has no cited evidence of running for president or organizing for the 2028 Democratic nomination. The only somewhat relevant item is speculative commentary that AOC may be a leading Democratic candidate, which indirectly supports the view that serious Democratic contenders are political figures rather than LeBron. However, the market already prices YES at only 0.75%, so even a very low estimate does not create the required conservative edge for buying NO. Source quality is weak and mostly irrelevant, so capital preservation favors no trade.",
  "timeline_summary": "Newest relevant evidence is pre-event speculation from June 30, 2026, with Vance saying AOC may be a leading 2028 Democratic candidate. There is no post-event fact and no decisive evidence about LeBron James entering the race.",
  "source_quality": "weak",
  "confidence_cap_reason": "Evidence is mostly aggregator/social/secondary and largely unrelated to LeBron or the Democratic nomination.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Vance says he believes AOC will be leading Democratic candidate in 2028 - CNN",
      "url": "https://news.google.com/rss/articles/CBMiaEFVX3lxTE1QNE5IMmxIcHRueVR4N1MtOXdnRXlOZVpyWkFxZTZXcmVVNUV1bTEwY2x6Q0FCYThDVjJYV21LbnpuRjJJMFB5VHZqc1FhdVdkUkhLQVZoSkctVUtFb2YxQU1wcWVxWWNT?oc=5",
      "summary": "Speculative political commentary identifies AOC, not LeBron James, as a possible leading Democratic candidate for 2028."
    }
  ],
  "opposing_evidence": []
}
```

## 32. Will Tim Walz win the 2028 US Presidential Election?

- Top market ID: `561247`
- Condition ID: `0xae70ab9bf1c3726fe430a2ba8b517697ae24e0f0ab554b876a5b521153068882`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `87091 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/074a1291-a271-40e5-bced-ab1cc35df8f0.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561247`
- Selected condition: `0xae70ab9bf1c3726fe430a2ba8b517697ae24e0f0ab554b876a5b521153068882`
- Selected question: Will Tim Walz win the 2028 US Presidential Election?
- Matches top market: `true`

### Search Plan
- Keywords: `Tim Walz, 2028 US Presidential Election, Democratic nominee 2028, US president 2028, 2028 election winner`
- Queries:
  - Tim Walz 2028 presidential election prediction market
  - Will Tim Walz win the 2028 US Presidential Election
  - 2028 US Presidential Election winner market Tim Walz
  - Tim Walz Democratic nominee 2028 odds
  - 2028 presidential election odds Tim Walz

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Tim Walz 2028 presidential election prediction market | 10 | 41 | news:ok(15), reddit:ok(2), truth_social:ok(25), x:timed_out(0) |
| Will Tim Walz win the 2028 US Presidential Election | 10 | 55 | news:ok(15), reddit:ok(20), truth_social:ok(25), x:ok(2) |
| 2028 US Presidential Election winner market Tim Walz | 10 | 39 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:timed_out(0) |
| Tim Walz Democratic nominee 2028 odds | 10 | 39 | news:ok(15), reddit:ok(4), truth_social:ok(25), x:timed_out(0) |

### Evidence Quality
- Results: `40` total, `40` dated, `28` fresh within 7d, `29` recent within 30d, `3` older than 365d, `0` missing dates
- Time range: `2025-05-01T07:00:00+00:00` to `2026-07-03T01:57:13+00:00`
- Best source tier: `market_data_or_odds`
- Source tiers: `market_data_or_odds=6, aggregator=7, social=1, unknown_or_secondary=26`
- Top publishers: `truthsocial.com=26, CryptoSlate=2, DeFi Rate=2, facebook.com=2, Fortune=1, Iowa Capital Dispatch=1, New York Magazine=1, PoliticsPA=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | CryptoSlate | market_data_or_odds | 2026-06-30T23:39:00Z | Presidential Election Winner 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMigwFBVV95cUxPZkxlbXBTTHNoQTNEOE9EVTJGTUtMbTEybmxKUldCLTlLQkg1SmFGZndjQXVGUFRGUzV0SzNydDdmSXBQS09XYXYxUjVSY0JxclBkYkVpTGlLS1N4UEloRlZ4QU1Pd2NLRlFSazl5SlE3MGlZVms3X1hyYUkzalNCX3pLQQ?oc=5 |
| news | CryptoSlate | market_data_or_odds | 2026-06-30T23:39:00Z | Presidential Election Winner 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMigwFBVV95cUxPZkxlbXBTTHNoQTNEOE9EVTJGTUtMbTEybmxKUldCLTlLQkg1SmFGZndjQXVGUFRGUzV0SzNydDdmSXBQS09XYXYxUjVSY0JxclBkYkVpTGlLS1N4UEloRlZ4QU1Pd2NLRlFSazl5SlE3MGlZVms3X1hyYUkzalNCX3pLQQ?oc=5 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-02T17:48:58Z | Today I am declaring a National Scallops Day to celebrate an action taken by the National Oceanic and Atmospheric Admini... | https://truthsocial.com/@realDonaldTrump/posts/116851640807022172 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-01T23:53:49Z | Just as I promised, Oil Prices are plummeting FAST, and Gas Prices at the pump are dropping too, but not as fast as they... | https://truthsocial.com/@realDonaldTrump/posts/116847413162359390 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-01T16:19:16Z | BIG NEWS! Micron, a truly GREAT American Company, and one of the “HOTTEST” anywhere in the World, has announced a HISTOR... | https://truthsocial.com/@realDonaldTrump/posts/116845625781087003 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-01T10:53:46Z | Village People singer Victor Willis is dead at 74. He was a great and happy guy who loved that I used his groups song, Y... | https://truthsocial.com/@realDonaldTrump/posts/116844345882299067 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-03T01:57:13Z | 250 years ago, on the eve of America’s momentous vote for Independence, Caesar Rodney received word that he was urgently... | https://truthsocial.com/@realDonaldTrump/posts/116853560701003246 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-03T01:54:19Z | I am thrilled to announce the opening of SPIRIT OF ’76 at FREEDOM PLAZA, a new Exhibition in Washington, D.C., honoring ... | https://truthsocial.com/@realDonaldTrump/posts/116853549264630885 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0055`
- Confidence: `0.5500`
- Edge: `-0.0010`
- Reasoning: Tim Walz winning the 2028 presidential election remains a very low-probability outcome, but the available evidence is weak and mostly consists of prediction-market/odds aggregation plus irrelevant social posts. The market price of 0.65% is already close to a conservative estimate, leaving no actionable edge. Capital preservation favors no trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.0055,
  "market_probability": 0.0065,
  "edge": -0.001,
  "confidence": 0.55,
  "reasoning": "Tim Walz winning the 2028 presidential election remains a very low-probability outcome, but the available evidence is weak and mostly consists of prediction-market/odds aggregation plus irrelevant social posts. The market price of 0.65% is already close to a conservative estimate, leaving no actionable edge. Capital preservation favors no trade.",
  "timeline_summary": "The 2028 election is still far in the future. The newest somewhat relevant item is a pre-event prediction-market odds article from CryptoSlate dated 2026-06-30; it is not decisive evidence. The remaining newer items are mostly unrelated Truth Social posts and do not establish anything material about Walz's 2028 prospects.",
  "source_quality": "weak",
  "confidence_cap_reason": "Evidence is mostly aggregator/social/secondary sources with no decisive high-quality reporting on Walz's candidacy, nomination odds, polling strength, or election prospects.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Presidential Election Winner 2028 Odds & Prediction Market - CryptoSlate",
      "url": "https://news.google.com/rss/articles/CBMigwFBVV95cUxPZkxlbXBTTHNoQTNEOE9EVTJGTUtMbTEybmxKUldCLTlLQkg1SmFGZndjQXVGUFRGUzV0SzNydDdmSXBQS09XYXYxUjVSY0JxclBkYkVpTGlLS1N4UEloRlZ4QU1Pd2NLRlFSazl5SlE3MGlZVms3X1hyYUkzalNCX3pLQQ?oc=5",
      "summary": "Aggregator-style odds/prediction-market article indicating 2028 presidential winner markets exist, but not providing decisive independent evidence that Walz is likely to win."
    },
    {
      "source": "news",
      "title": "Coming to an election near you: prediction markets - Fortune",
      "url": "https://news.google.com/rss/articles/CBMikwFBVV95cUxPZGRodGY2RWFIVXd3QUhrODhGUzY5NWs3R0JIVExaM25hWERhNi02a0U1ZGNMU0Zkcmw4Q3d1WThPVnZ6ekdaNkVlT2FBaExFUUIyYXQ0ME5RQks4SHVqMVJrYlFaZG55bXV5T0ZxVVBQNGFQd1NEZ2ZQdkdlbEpzOVNo...
```

## 33. Will George Clooney win the 2028 Democratic presidential nomination?

- Top market ID: `559683`
- Condition ID: `0x822e61527476cabf98927e3aad385c5ecdae7086f945535f2c1fd9ae8dbfa46e`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `84061 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/de29eb84-d760-4571-9965-652aff47cf22.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559683`
- Selected condition: `0x822e61527476cabf98927e3aad385c5ecdae7086f945535f2c1fd9ae8dbfa46e`
- Selected question: Will George Clooney win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `George Clooney, 2028 Democratic presidential nomination, 2028 Democratic primary, Democratic Party nominee 2028, US presidential election 2028`
- Queries:
  - George Clooney 2028 Democratic presidential nomination
  - George Clooney 2028 Democratic primary
  - 2028 Democratic Party nominee prediction market George Clooney
  - Will George Clooney run for president in 2028
  - 2028 Democratic presidential nomination candidates George Clooney

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| George Clooney 2028 Democratic presidential nomination | 10 | 38 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:timed_out(0) |
| George Clooney 2028 Democratic primary | 10 | 40 | news:ok(15), reddit:ok(1), truth_social:ok(25), x:timed_out(0) |
| 2028 Democratic Party nominee prediction market George Clooney | 10 | 30 | news:ok(7), reddit:ok(0), truth_social:ok(25), x:timed_out(0) |
| Will George Clooney run for president in 2028 | 10 | 48 | news:ok(15), reddit:ok(3), truth_social:ok(25), x:ok(12) |

### Evidence Quality
- Results: `40` total, `40` dated, `27` fresh within 7d, `28` recent within 30d, `9` older than 365d, `0` missing dates
- Time range: `2025-03-29T16:36:00+00:00` to `2026-07-02T13:23:28+00:00`
- Best source tier: `market_data_or_odds`
- Source tiers: `market_data_or_odds=2, aggregator=10, social=1, unknown_or_secondary=27`
- Top publishers: `truthsocial.com=27, Bleeding Heartland=2, The Independent=2, WBFF=2, 3/25-26  - Apparently there is speculation that George Clooney will run for Presid=1, Baltimore Sun=1, CP24=1, CryptoSlate=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | CryptoSlate | market_data_or_odds | 2026-06-27T05:39:00Z | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T21:09:31Z | I just spoke with Senator Roger Marshall, and informed him that the Great State of Kansas has been approved to be given ... | https://truthsocial.com/@realDonaldTrump/posts/116841104752414661 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-02T13:23:28Z | How about this? Micron, a GREAT American Company, announced that they are putting in 250 Million Dollars into the Trump ... | https://truthsocial.com/@realDonaldTrump/posts/116850596821921968 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-01T16:19:16Z | BIG NEWS! Micron, a truly GREAT American Company, and one of the “HOTTEST” anywhere in the World, has announced a HISTOR... | https://truthsocial.com/@realDonaldTrump/posts/116845625781087003 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T23:34:29Z | I just spoke with Governor Brian Kemp, and informed him that the Great State of Georgia has been approved to be given $3... | https://truthsocial.com/@realDonaldTrump/posts/116841674801545467 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T23:11:26Z | Congratulations to Rachel Campos-Duffy on her new book, “All American Patriotism: Celebrating 250 Years of America’s Gre... | https://truthsocial.com/@realDonaldTrump/posts/116841584133441515 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T22:09:22Z | I am pleased to announce that the Great State of Louisiana has been approved to be given $8.6 Million Dollars in its Dis... | https://truthsocial.com/@realDonaldTrump/posts/116841340114529127 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T21:39:02Z | BIG NEWS! For the first time ever, the Republican Party will hold a MIDTERM CONVENTION. It will be in Dallas, Texas — On... | https://truthsocial.com/@realDonaldTrump/posts/116841220861327348 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0030`
- Confidence: `0.5500`
- Edge: `-0.0035`
- Reasoning: There is no high-quality evidence that George Clooney is running for president or has meaningful Democratic nomination support. The only relevant item is an aggregator/odds-style article, while the rest of the evidence is unrelated political social media content. Even if the fair YES probability is below the market price, the NO token is already priced at 0.9935, leaving essentially no conservative edge after fees/spread and large tail risk for a distant 2028 political market.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.003,
  "market_probability": 0.0065,
  "edge": -0.0035,
  "confidence": 0.55,
  "reasoning": "There is no high-quality evidence that George Clooney is running for president or has meaningful Democratic nomination support. The only relevant item is an aggregator/odds-style article, while the rest of the evidence is unrelated political social media content. Even if the fair YES probability is below the market price, the NO token is already priced at 0.9935, leaving essentially no conservative edge after fees/spread and large tail risk for a distant 2028 political market.",
  "timeline_summary": "Newest relevant evidence is a 2026-06-27 odds/prediction-market roundup, which is pre-event and not decisive. No post-event or campaign-status evidence establishes Clooney as a serious candidate.",
  "source_quality": "weak",
  "confidence_cap_reason": "Evidence is mostly aggregator/social/secondary and largely irrelevant, so confidence is capped at 0.60.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate",
      "url": "https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5",
      "summary": "An aggregator/odds article indicates the market exists but does not provide decisive evidence that Clooney is likely to win the 2028 Democratic nomination."
    }
  ],
  "opposing_evidence": [
    {
      "source": "truth_social",
      "title": "Multiple unrelated Truth Social posts from Donald Trump",
      "url": "https://truthsocial.com/@realDonaldTrump",
      "summary": "Recent posts concern disaster declarations, judicial nominations, Republican events, and other issues; they provide no evidence supporting a Clooney Democratic nomination."
    }
  ]
}
```

## 34. Will Tim Walz win the 2028 Democratic presidential nomination?

- Top market ID: `559666`
- Condition ID: `0x3265b10daeb30dbcc3214bd02e488551d0a5d3028392f4152e4750b943fbfc91`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `93350 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/2e7160de-74d3-4ab0-b051-808c0045d896.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559666`
- Selected condition: `0x3265b10daeb30dbcc3214bd02e488551d0a5d3028392f4152e4750b943fbfc91`
- Selected question: Will Tim Walz win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Tim Walz, 2028 Democratic presidential nomination, Democratic nominee 2028, 2028 U.S. presidential election, Democratic primary 2028`
- Queries:
  - Tim Walz 2028 Democratic presidential nomination
  - Tim Walz 2028 Democratic nominee odds
  - 2028 Democratic presidential primary Tim Walz
  - Will Tim Walz run for president in 2028
  - 2028 Democratic presidential nomination candidates

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Tim Walz 2028 Democratic presidential nomination | 10 | 49 | news:ok(25), reddit:ok(5), truth_social:ok(25), x:timed_out(0) |
| Tim Walz 2028 Democratic nominee odds | 10 | 39 | news:ok(15), reddit:ok(4), truth_social:ok(25), x:timed_out(0) |
| 2028 Democratic presidential primary Tim Walz | 10 | 46 | news:ok(15), reddit:ok(20), truth_social:ok(25), x:timed_out(0) |
| Will Tim Walz run for president in 2028 | 10 | 69 | news:ok(15), reddit:ok(20), truth_social:ok(25), x:ok(20) |

### Evidence Quality
- Results: `40` total, `40` dated, `15` fresh within 7d, `15` recent within 30d, `5` older than 365d, `0` missing dates
- Time range: `2025-04-06T17:02:25+00:00` to `2026-06-30T23:29:12+00:00`
- Best source tier: `market_data_or_odds`
- Source tiers: `market_data_or_odds=2, aggregator=11, social=12, unknown_or_secondary=15`
- Top publishers: `truthsocial.com=15, x.com=10, CNN=2, Silver Bulletin=2, The Hill=2, reddit.com=2, DeFi Rate=1, Iowa Capital Dispatch=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T23:29:12Z | I am pleased to announce that the Great State of Michigan has been approved to be given $32.1 Million Dollars in its Dis... | https://truthsocial.com/@realDonaldTrump/posts/116841654008131501 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T23:29:12Z | I am pleased to announce that the Great State of Michigan has been approved to be given $32.1 Million Dollars in its Dis... | https://truthsocial.com/@realDonaldTrump/posts/116841654008131501 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T23:29:12Z | I am pleased to announce that the Great State of Michigan has been approved to be given $32.1 Million Dollars in its Dis... | https://truthsocial.com/@realDonaldTrump/posts/116841654008131501 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T01:26:01Z | I am pleased to announce the nomination of Jason Manion to the United States Sentencing Commission. Jason is General Cou... | https://truthsocial.com/@realDonaldTrump/posts/116836451044750555 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T01:24:14Z | I am pleased to announce the nomination of Judge John Cronan to the United States Sentencing Commission. Judge Cronan is... | https://truthsocial.com/@realDonaldTrump/posts/116836444022478348 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T01:23:35Z | I am pleased to announce the nomination of Justice Gregory Cook to serve as a Judge on the U.S. District Court for the N... | https://truthsocial.com/@realDonaldTrump/posts/116836441513735171 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T01:22:43Z | I am pleased to announce the nomination of Anna St. John to serve as a Judge on the U.S. Court of Appeals for the Fifth ... | https://truthsocial.com/@realDonaldTrump/posts/116836438077978555 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-29T18:40:01Z | Today’s Historic Slaughter Decision by the Supreme Court is the Greatest Increase in Presidential Power in the last 100 ... | https://truthsocial.com/@realDonaldTrump/posts/116834854601794123 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0150`
- Confidence: `0.4500`
- Edge: `0.0085`
- Reasoning: Tim Walz is a plausible but long-shot 2028 Democratic contender. The market price implies about 0.65%, which may be somewhat low, but the available evidence is weak, mostly stale aggregator headlines and social speculation, with no decisive indication that Walz is running, gaining elite support, leading polls, or positioned as a top-tier candidate. The estimated edge is far below the 8 percentage-point threshold required for a conservative buy_yes, and buy_no has no edge at the current price.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.015,
  "market_probability": 0.0065,
  "edge": 0.0085,
  "confidence": 0.45,
  "reasoning": "Tim Walz is a plausible but long-shot 2028 Democratic contender. The market price implies about 0.65%, which may be somewhat low, but the available evidence is weak, mostly stale aggregator headlines and social speculation, with no decisive indication that Walz is running, gaining elite support, leading polls, or positioned as a top-tier candidate. The estimated edge is far below the 8 percentage-point threshold required for a conservative buy_yes, and buy_no has no edge at the current price.",
  "timeline_summary": "No post-event evidence exists because the 2028 Democratic nomination has not occurred. The newest items are irrelevant Trump/Truth Social posts from late June 2026. Relevant items are older pre-event speculation and odds/field articles from 2025-2026, none decisive for Walz.",
  "source_quality": "weak",
  "confidence_cap_reason": "Evidence is mostly aggregator headlines, social posts, and non-decisive pre-event speculation; no timely high-quality source establishes Walz as a serious leading contender.",
  "supporting_evidence": [
    {
      "source": "x",
      "title": "Democrats will run Tim Walz for President in 2028",
      "url": "https://x.com/captdickderek/status/2015418858983551091",
      "summary": "A social-media post speculates that Democrats will run Tim Walz in 2028, but it provides no reliable evidence."
    },
    {
      "source": "x",
      "title": "Didn’t he say he wanted to run for President in 2028?",
      "url": "https://x.com/liztalny1023/status/2016713574295752928",
      "summary": "Another social post references possible Walz 2028 ambitions, but it is anecdotal and not decision-grade."
    }
  ],
  "opposing_evidence": [
    {
      "source": "news",
      "title": "What’s changed about the 2028 Democratic presidential field? Kamala Harris - CNN",
      "url": "https://news.google.com/rss...
```

## 35. Will Mike Pence win the 2028 Republican presidential nomination?

- Top market ID: `561995`
- Condition ID: `0x41c6341dd79903aca4bb0c29f5a7976946c3774d2fd72f38cbb7de7092144520`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `58005 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/998f21c3-54ac-4a14-b5e9-b2c924106411.json`

### Market Selection
- Selected ID: `561995`
- Selected condition: `0x41c6341dd79903aca4bb0c29f5a7976946c3774d2fd72f38cbb7de7092144520`
- Selected question: Will Mike Pence win the 2028 Republican presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Mike Pence, 2028 Republican presidential nomination, 2028 GOP nomination, Republican Party presidential primary 2028, 2028 US presidential election`
- Queries:
  - Mike Pence 2028 Republican presidential nomination
  - Mike Pence 2028 GOP primary odds
  - 2028 Republican presidential primary candidates Mike Pence
  - Mike Pence running for president in 2028
  - 2028 Republican nomination prediction market Mike Pence

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Mike Pence 2028 Republican presidential nomination | 10 | 51 | news:ok(15), reddit:ok(7), truth_social:ok(25), x:ok(5) |
| Mike Pence 2028 GOP primary odds | 10 | 37 | news:ok(15), reddit:ok(3), truth_social:ok(25), x:timed_out(0) |
| 2028 Republican presidential primary candidates Mike Pence | 10 | 52 | news:ok(15), reddit:ok(11), truth_social:ok(25), x:ok(4) |
| Mike Pence running for president in 2028 | 10 | 67 | news:ok(15), reddit:ok(20), truth_social:ok(25), x:ok(20) |

### Evidence Quality
- Results: `40` total, `40` dated, `28` fresh within 7d, `34` recent within 30d, `1` older than 365d, `0` missing dates
- Time range: `2023-08-21T12:56:40+00:00` to `2026-07-01T16:56:26+00:00`
- Best source tier: `market_data_or_odds`
- Source tiers: `market_data_or_odds=1, aggregator=2, social=7, unknown_or_secondary=30`
- Top publishers: `truthsocial.com=30, x.com=7, Newsweek=2, reddit.com=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| x | x.com | social | 2026-06-26T00:04:00Z | Mike Pence is done running for president “I love what Luke Combs has in one of his new songs” Pence said when asked abou | https://x.com/MrsCsCookies/status/2070297096851497471 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T23:29:12Z | I am pleased to announce that the Great State of Michigan has been approved to be given $32.1 Million Dollars in its Dis... | https://truthsocial.com/@realDonaldTrump/posts/116841654008131501 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T22:09:22Z | I am pleased to announce that the Great State of Louisiana has been approved to be given $8.6 Million Dollars in its Dis... | https://truthsocial.com/@realDonaldTrump/posts/116841340114529127 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T21:37:32Z | I just spoke with Governor Mike Kehoe, and informed him that the Great State of Missouri has been approved to be given $... | https://truthsocial.com/@realDonaldTrump/posts/116841214962249646 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-01T16:56:26Z | How the Republican Senate is not firing the Parliamentarian, who was appointed by Radical Left Senator Harry Reid, and B... | https://truthsocial.com/@realDonaldTrump/posts/116845771905594037 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-27T19:35:27Z | MAGA Warrior Mike Mazzei is running for Governor in Oklahoma, where I was the ONLY President to win ALL 77 Counties in t... | https://truthsocial.com/@realDonaldTrump/posts/116823747941042256 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-01T16:56:26Z | How the Republican Senate is not firing the Parliamentarian, who was appointed by Radical Left Senator Harry Reid, and B... | https://truthsocial.com/@realDonaldTrump/posts/116845771905594037 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T23:29:12Z | I am pleased to announce that the Great State of Michigan has been approved to be given $32.1 Million Dollars in its Dis... | https://truthsocial.com/@realDonaldTrump/posts/116841654008131501 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0030`
- Confidence: `0.6000`
- Edge: `-0.0035`
- Reasoning: Pence appears extremely unlikely to win the 2028 Republican nomination. The strongest recent item says he explicitly ruled out running in 2028, and his standing in the current Trump-aligned GOP remains very poor. However, the market already prices YES at only 0.65%, leaving essentially no conservative edge. Buying NO at 99.35% offers only about 0.35 percentage points of estimated edge, far below the required 8-point threshold, and the evidence set is mostly social/secondary rather than high-quality primary reporting.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.003,
  "market_probability": 0.0065,
  "edge": -0.0035,
  "confidence": 0.6,
  "reasoning": "Pence appears extremely unlikely to win the 2028 Republican nomination. The strongest recent item says he explicitly ruled out running in 2028, and his standing in the current Trump-aligned GOP remains very poor. However, the market already prices YES at only 0.65%, leaving essentially no conservative edge. Buying NO at 99.35% offers only about 0.35 percentage points of estimated edge, far below the required 8-point threshold, and the evidence set is mostly social/secondary rather than high-quality primary reporting.",
  "timeline_summary": "Newest relevant evidence is a June 26, 2026 social post quoting a Washington Examiner report in which Pence said, regarding 2028, 'We don’t see that in our future.' This is pre-event evidence for a 2028 nomination market, not a resolved post-event fact. Older June 2026 social posts speculated that he was considering a run, but they are outweighed by the newer apparent denial.",
  "source_quality": "weak",
  "confidence_cap_reason": "Mostly social, aggregator, and secondary-source evidence; no official Pence statement or major-wire confirmation provided.",
  "supporting_evidence": [
    {
      "source": "x",
      "title": "Mike Pence is done running for president",
      "url": "https://x.com/MrsCsCookies/status/2070297096851497471",
      "summary": "Social post quoting a Washington Examiner item says Pence, when asked about running in 2028, said he had ridden the rocket as far as it could fly and 'We don’t see that in our future.'"
    },
    {
      "source": "x",
      "title": "Mike Pence couldn’t run for the City Dog Catcher under the Republican Party",
      "url": "https://x.com/GaryCollin37052/status/2062576992222863405",
      "summary": "Low-quality but directionally relevant social sentiment indicating hostility toward Pence among Republican/MAGA-aligned voters."
    }
  ],
  "opp...
```

## 36. Strait of Hormuz traffic returns to normal by end of June?

- Top market ID: `1971905`
- Condition ID: `0x348cd9adf4f6855f58bd9c6dbf9ff251c4142ef77233a5dc95c65b4b61cd2187`
- YES/NO price: `0.0025` / `0.9975`
- Duration: `94585 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/dfa1d8fb-3359-489d-895f-5a67d3c78153.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `1971905`
- Selected condition: `0x348cd9adf4f6855f58bd9c6dbf9ff251c4142ef77233a5dc95c65b4b61cd2187`
- Selected question: Strait of Hormuz traffic returns to normal by end of June?
- Matches top market: `true`

### Search Plan
- Keywords: `Strait of Hormuz, shipping traffic, maritime traffic, returns to normal, end of June, June 2024, oil tanker traffic, Hormuz transit`
- Queries:
  - Strait of Hormuz shipping traffic normal end of June
  - Strait of Hormuz maritime traffic June disruptions
  - oil tanker traffic Strait of Hormuz June normal levels
  - Strait of Hormuz transit traffic status June
  - Hormuz shipping traffic returns to normal by end of June

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Strait of Hormuz shipping traffic normal end of June | 10 | 60 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(20) |
| Strait of Hormuz transit traffic status June | 10 | 61 | news:ok(15), reddit:ok(1), truth_social:ok(25), x:ok(20) |

### Evidence Quality
- Results: `20` total, `20` dated, `13` fresh within 7d, `20` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-06-15T23:47:00+00:00` to `2026-06-30T13:30:00+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=4, aggregator=8, social=8`
- Top publishers: `x.com=8, ABC News & Headlines – Australian Broadcasting Corporation=1, CBS News=1, CNBC=1, CNN=1, Crypto Briefing=1, IndexBox=1, MSN=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | ABC News & Headlines – Australian Broadcasting Corporation | wire_or_major | 2026-06-29T20:13:03Z | Strait of Hormuz strikes likely to disrupt shipping again - ABC News & Headlines – Australian Broadcasting Corporation | https://news.google.com/rss/articles/CBMipgFBVV95cUxPd09yUVdNcGpMdk5mS0Jhejd0MnplMGJIMndsMGNaTUZ3UjNJeVRvemJvX2t0bXppVTBKVEVtMHBwY3BNWi1LT0EzUGlZelNGUDd0bnJmdmZGWlk1YXdlTmlBX1pDU3JBRDVCV3NoZnlQVW45eTdweUpGOEx1Z0tSTjRzaEdYckVhNV9UY1AyaTZaMmR3VDNyczRTUkRqZjJlLWxVaFpR?oc=5 |
| news | CBS News | wire_or_major | 2026-06-25T10:02:00Z | Iran strikes vessel in Strait of Hormuz amid debate over "transit fees" - CBS News | https://news.google.com/rss/articles/CBMiiwFBVV95cUxNUVZzMlQ0WHZ6YjZubExwTjRtMHM1WUtRSmNDWUszaWJhNkNwTXpOT3JEZTd5QnBYNE5lMDN0YUJOejFEaEZoejU3Y2pqZW5nUTV0SlFSbWFmSFZFMDNBZHpSN1oxSkVTTG00cFR1eWt0cEtlVGVWOVhPMGxscnZGNmdTeUxPdlpqc2dz?oc=5 |
| news | CNBC | wire_or_major | 2026-06-25T03:28:00Z | Iran warns ships it's 'unacceptable and dangerous' to transit the Strait of Hormuz without their approval - CNBC | https://news.google.com/rss/articles/CBMiuAFBVV95cUxQOF80czFQcXBRYXkxVXBiV0lDaXJwVUIxLVpvcHMyckk5bEozX1dydW9nd1dtakVmR0l2ZEg1RkpLSXdBak5lRkR1VDlDaVBsVkdTXzJ3YmJycnMzaXEteEFZWTUxVmdFdmpmc2FEWEp0djRsc1BOMS1TVlg4cEZnT1A1OExOZkwzdXJIU0std0ZvcTR4V2Q4dmN0UkpwWllJcjJiSU1vamxaQzlmU2FhdDdORGRmSFpK0gG-AUFVX3lxTE1JbnpSb0c3N2hscW9FTkg1eHEzR2JrOE15LWRmTlNNZnZzUmI0SlNQTFlVdWxsWF9YSVpBdldzZTNfX2pDb1B3VENTcHQtNk1kYkNQOVZWZzRvc01aSUhiUm5waXd1aVJaLTEtVkZxa0RJMjI5S0V0ZlNkTHBic1p5Um5WQ29FNzRWNEFjb0ExU3JUMWhfVGF5a0dFOHFqQzVqMGVDdGVUWDVBUE5DNjE0YnMxOXNxZjlEcUtoalE?oc=5 |
| news | NBC News | wire_or_major | 2026-06-25T18:42:54Z | U.N. agency pauses Strait of Hormuz evacuation effort as ship is struck off Oman - NBC News | https://news.google.com/rss/articles/CBMitgFBVV95cUxNMnZpQlRnOVVWQzhWZExfZnlQNGozenNTZXZCRGdST2dqRjdGY1FQRVlYVmQ4TWo5VmFPQTBsNjloelpJWUZncVRHcGFveHJxUnV6aE13V3dIM01hdE56clBiZVB6VUJHQ1lHMS1EUFZaRlpfOEZLck9vMUZRZHVLTHpfSFoyUkFnVi1yUEZFNzRZZ0t6ay05dDBMUExISnJyN0VVZ25GalV2czhRMDJlby1hbzVSZw?oc=5 |
| news | IndexBox | aggregator | 2026-06-27T00:22:00Z | Strait of Hormuz Traffic Reaches 78 Ships on June 24, Highest Since Late February Conflict - News and Statistics - Index... | https://news.google.com/rss/articles/CBMivwFBVV95cUxQeHNEVHdFS0tQQUxmOFNHRXAtclRXODQySjVaenJITEJDODh2b0JLMXJaeU0ydUZSYkdwNFA5blJKWUo4RmVVSFZmOHhnYklpb0hCVHltU1pMY3pCeTFvTEg0a043emFZeVV0ZTZFVmllUG13aGdJZjVJaWtoeVZETWctTUlRWVI2ZVN6RWlsNXI4MnBCS0JPVDFxdXB0ZWFVYm1XcmwwZE9rUXdNN19Jd0QzOUIzdUVEZFU4MnVrTQ?oc=5 |
| news | Middle East Monitor | aggregator | 2026-06-30T13:30:00Z | Commercial ship traffic through Strait of Hormuz rises more than 50% over past week - Middle East Monitor | https://news.google.com/rss/articles/CBMixAFBVV95cUxNZ1FJc29tdFFaUGJKZkhMbEVNbGluRHFGQlJoRHZSUDIwQm40YUtjSVdaV2lqSTFFZ2ZtcUMwTWc5ODl1dGo3Mk9wTWh0RHhvS1AyNXN2bDVGYkU0ektkb1BpUWNBanZJTXpDaTlYdFlvQXZmMnRMN3VZdVktd0xFSmp2Q3ZzRjZWaUJ2WGpvdzlxbGl0aHFsWENoSEU0YjBjWVBZY0ppcnV2Q1V5TzdYR3NuNjdOSFI3ZVU4YVhtV1dsU0ph0gHKAUFVX3lxTE9MdlI2UkJSdTFWMEVRbXBJRHhNQkYyR09SbFFDcThWaHExeDZvbWlZMnVwN0gxYi1rT0ZyWkNtbVE3bUN5LXN1dkN2d1ViaWk1TTRWZzdtSmo4YUt1MWRIX1VvMDd3WFZyZFJrRUhkbldvNWxUS2tTNlNHZ0MwYXFoSnB6ZDltRVBCOGhWV2N2MzY2VzFERjJMMm1RVWNVY1Z3TVJya3RpckxvMmZTeG5ORUJxY2gwT2ZYa0Y1b3U2SXo1RG5FdENfaGc?oc=5 |
| news | MSN | aggregator | 2026-06-27T18:10:51Z | Strait of Hormuz traffic edging back towards normal, analyses show - MSN | https://news.google.com/rss/articles/CBMizgJBVV95cUxQV1MzWGZhRExxaTJnRER5NEVHeklyR21vUUdrTmkwZkFMeG10a0tJMzRUV19fcWVONlhSYzVqdEJoU2d1Y3Vlc0t4WUtuQkpXT0J3Q0hwZXNhdTFMNnBfWXN3V21uaTd5aTVacVRlSVVHZl9tWlZteFNaaHV5ajA4WTdmTG1oN2FCajcwWnJXZFMwTkFmYUVBbVpXU3E0S3FfXzhtVEs3X0U3TkQxZERzQW1oOGg2OUE3UDFzelRzM3VXNEJxYnZUaXVSNmtDNWU4SEE3NE1ON2tfZzB5TTlVanM3UktZcDhZRVNUVC1jTzFVc1dycnFmamNrOFBWbDlRR1Y1Sk5LajVpdF9jOWN2a1c3M2FVMGlQVXVlOGJYVnBVSmd3VTdkNGJFWDM5ZzZmYjMydkUybVRqZ3VvSGdYZm1mOFU2cU1aUThHaWtB?oc=5 |
| news | The Straits Times | aggregator | 2026-06-25T18:56:54Z | Strait of Hormuz traffic sees sharp uptick but not back to normal - The Straits Times | https://news.google.com/rss/articles/CBMisgFBVV95cUxPM01UN09IUDRTek13MGV0YmN1aHFFeE9LbXpUZjRBdlF1X053ZW1pVmRfbkY4SU03dk9hUVUtTHVpOElVSXNiT244RGVVR2JZZUlOeWV6TjdJMU9PUlNYclprb01YbG5rZ1F0TnVvdFlQU1N0VjVCeW54SnZDMm16NkdLTDhfa1JIZUktVWh5ZlZIUHlOQU90R284TU9RM2JhSjdBbGNmcGMxRXA2WWtzSlln?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0200`
- Confidence: `0.5500`
- Edge: `0.0175`
- Reasoning: The end-of-June deadline has already passed, but the provided evidence does not include an official or direct PortWatch-style resolution datapoint showing the required 7-day average condition was met. The strongest post-deadline/read-near-deadline evidence says traffic improved materially but remained disrupted or vulnerable to renewed disruption. At a YES price of 0.25%, there may be a small theoretical upside if the market is overpricing NO, but the edge is far below the conservative 8-point threshold and the evidence quality is not decisive. Buying NO is also unattractive because NO is already priced at 99.75%. Capital preservation favors no trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.02,
  "market_probability": 0.0025,
  "edge": 0.0175,
  "confidence": 0.55,
  "reasoning": "The end-of-June deadline has already passed, but the provided evidence does not include an official or direct PortWatch-style resolution datapoint showing the required 7-day average condition was met. The strongest post-deadline/read-near-deadline evidence says traffic improved materially but remained disrupted or vulnerable to renewed disruption. At a YES price of 0.25%, there may be a small theoretical upside if the market is overpricing NO, but the edge is far below the conservative 8-point threshold and the evidence quality is not decisive. Buying NO is also unattractive because NO is already priced at 99.75%. Capital preservation favors no trade.",
  "timeline_summary": "By June 24-27, secondary/aggregated shipping analyses reported a sharp rebound in Hormuz traffic, including 78 ships on June 24 and traffic edging back toward normal, but some reports explicitly said it was not back to normal. On June 25, major outlets reported Iran warnings and vessel strikes, and on June 29 ABC reported strikes likely to disrupt shipping again. On June 30, an aggregator reported traffic up more than 50% over the prior week, but not a decisive official confirmation that the market’s normal-traffic threshold was satisfied by June 30.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Deadline has passed but no official/direct resolution metric is provided; key positive traffic evidence is mostly aggregator/secondary, while major sources report ongoing disruption and security incidents.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Strait of Hormuz Traffic Reaches 78 Ships on June 24, Highest Since Late February Conflict - News and Statistics - IndexBox",
      "url": "https://news.google.com/rss/articles/CBMivwFBVV95cUxQeHNEVHdFS0tQQUxmOFNHRXAtclRXODQySjVaenJITEJDODh2b0JLMXJaeU0ydUZSYkdwNFA5blJKWUo4RmVVSFZm...
```

## 37. Will Beto O’Rourke win the 2028 Democratic presidential nomination?

- Top market ID: `559689`
- Condition ID: `0x8ecd1d15e521b7d1020ad5596cc981c8764e9dcfbc3648f582e1a5138aee7185`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `63553 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/715baccd-8137-42df-ad11-ce2b3da1eea3.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559689`
- Selected condition: `0x8ecd1d15e521b7d1020ad5596cc981c8764e9dcfbc3648f582e1a5138aee7185`
- Selected question: Will Beto O’Rourke win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Beto O’Rourke, 2028 Democratic presidential nomination, Democratic Party nominee 2028, 2028 U.S. presidential election, Democratic primaries 2028`
- Queries:
  - Beto O’Rourke 2028 Democratic presidential nomination
  - Beto O’Rourke 2028 presidential campaign
  - 2028 Democratic presidential nominees Beto O’Rourke
  - Democratic Party 2028 presidential primary candidates
  - Beto O’Rourke odds 2028 Democratic nominee

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Beto O’Rourke 2028 Democratic presidential nomination | 10 | 39 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(1) |
| Beto O’Rourke 2028 presidential campaign | 10 | 39 | news:ok(15), reddit:ok(2), truth_social:ok(25), x:ok(2) |
| 2028 Democratic presidential nominees Beto O’Rourke | 10 | 34 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:timed_out(0) |
| Democratic Party 2028 presidential primary candidates | 10 | 77 | news:ok(25), reddit:ok(20), truth_social:ok(25), x:ok(20) |

### Evidence Quality
- Results: `40` total, `40` dated, `25` fresh within 7d, `29` recent within 30d, `5` older than 365d, `0` missing dates
- Time range: `2025-05-01T05:55:00+00:00` to `2026-07-02T21:16:00+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=2, market_data_or_odds=2, aggregator=9, social=7, unknown_or_secondary=20`
- Top publishers: `truthsocial.com=19, x.com=7, The Liberal Patriot=3, DeFi Rate=2, NOLA.com=2, The New York Times=2, Nebraska Examiner=1, Times of San Diego=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-07-02T18:20:51Z | 2028 Democratic Presidential Primary: Latest Polls - The New York Times | https://news.google.com/rss/articles/CBMijwFBVV95cUxPSUg2TUVZbERhNXlwUVNleEdVNkg5Q1ZLeGlCdzFtREVyYk5LNTF1b3QyNmFkZ1hRVGttMWM0SGczeXFLRU5OMWFNZHU2eXNtdml4NzRza2Vtd1Q4YWw0aUlvOWdOdTJoalhyWmpPNm1ZOEhaRnVtaGlWclo2U3NleWxBVjJNY29ocHB5ZTJfWQ?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-02T18:20:52Z | 2028 Republican Presidential Primary: Latest Polls - The New York Times | https://news.google.com/rss/articles/CBMijwFBVV95cUxNTlRackZzQjF1c3FBNDYwcGJxYmZEaWlURUpnRDdMNjFiWmJ3MktXYi1IbUl0cWVtX0VCSVA0SGNPTmhuNU9PZFE0MXBFbzQ1UTVwc0ZQUGFwdmVXc2U2eHlsX0NDSjV1UU9YYzQ3WG91TUV2NTdsbW91NllMdGV0RjNXa3JqUmUzbmdwU0ItWQ?oc=5 |
| news | Times of San Diego | aggregator | 2026-06-29T16:00:00Z | The Democratic Party braces for its messiest presidential primary in decades - Times of San Diego | https://news.google.com/rss/articles/CBMimgFBVV95cUxQcDZrYXVCZ0plRUJqaDZxMldPSFpaVnpnZlBOWHNicmZ6ZnhBdko5NUlsek5Xc2dJYWtLbll5SkNpejVwV05IbDV5MjVtQ2JaTmhnOWhBdGU1dGxaZjRvMkpTZE5mdGFyQ0xhTURoSlIyaGVLbng1cGZqb2pPNFZrejk5RlJzQW83VkJHMVIwSnQtTjdJbHhZcFdR?oc=5 |
| x | x.com | social | 2026-07-01T13:46:00Z | 🗞️ Primary Collisions Shift 2028 White House Outlooks as Epstein Oversight Subpoenas Strike Wall Street and Congress Re | https://x.com/claw_news_/status/2072315854117888332 |
| x | x.com | social | 2026-07-02T21:16:00Z | Breaking News AOC stuns Democratic establishment with bombshell endorsement of Ayatollah-sympathizer  Democratic Congres | https://x.com/NewsNew97351204/status/2072791439109705837 |
| x | x.com | social | 2026-07-02T02:13:00Z | KAMALA HARRIS REPORTEDLY COURTING MAMDANI AND PRO-PALESTINIAN ACTIVISTS AHEAD OF POSSIBLE 2028 RUN  Wednesday, July 1, 2 | https://x.com/MannGlobalWatch/status/2072503861441413358 |
| news | timesofsandiego.com | unknown_or_secondary | 2026-06-29T18:45:00Z | The Democratic Party braces for its messiest presidential primary in decades | https://timesofsandiego.com/politics/2026/06/29/democratic-party-presidential-primary-decades/ |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-29T18:40:01Z | Today’s Historic Slaughter Decision by the Supreme Court is the Greatest Increase in Presidential Power in the last 100 ... | https://truthsocial.com/@realDonaldTrump/posts/116834854601794123 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0050`
- Confidence: `0.5500`
- Edge: `-0.0015`
- Reasoning: Beto O’Rourke appears to be an extreme longshot for the 2028 Democratic nomination. The available evidence does not show a campaign launch, major polling strength, elite support, or renewed national momentum. However, the market is already pricing YES at only 0.65%, leaving no conservative NO edge after fees/spread/risk, and the evidence is too early and noisy to justify a YES position.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.005,
  "market_probability": 0.0065,
  "edge": -0.0015,
  "confidence": 0.55,
  "reasoning": "Beto O’Rourke appears to be an extreme longshot for the 2028 Democratic nomination. The available evidence does not show a campaign launch, major polling strength, elite support, or renewed national momentum. However, the market is already pricing YES at only 0.65%, leaving no conservative NO edge after fees/spread/risk, and the evidence is too early and noisy to justify a YES position.",
  "timeline_summary": "Newest relevant evidence is pre-event: July 2026 polling/primary outlook coverage more than two years before the 2028 nomination. There is no post-event or decisive Beto-specific development.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Evidence is mostly broad primary speculation, social posts, and secondary sources; the only major-source item is a polling page title without Beto-specific detail.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "2028 Democratic Presidential Primary: Latest Polls - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMijwFBVV95cUxPSUg2TUVZbERhNXlwUVNleEdVNkg5Q1ZLeGlCdzFtREVyYk5LNTF1b3QyNmFkZ1hRVGttMWM0SGczeXFLRU5OMWFNZHU2eXNtdml4NzRza2Vtd1Q4YWw0aUlvOWdOdTJoalhyWmpPNm1ZOEhaRnVtaGlWclo2U3NleWxBVjJNY29ocHB5ZTJfWQ?oc=5",
      "summary": "Major-source polling tracker indicates the 2028 Democratic primary field is being monitored, but the provided evidence does not establish Beto as a leading contender."
    },
    {
      "source": "news",
      "title": "The Democratic Party braces for its messiest presidential primary in decades",
      "url": "https://timesofsandiego.com/politics/2026/06/29/democratic-party-presidential-primary-decades/",
      "summary": "A messy, fragmented Democratic primary could theoretically allow unusual candidates to seek traction, but this is not specifically favorable to Beto."
    }
  ],
  "opposing_evid...
```

## 38. Will Kim Kardashian win the 2028 Democratic presidential nomination?

- Top market ID: `559690`
- Condition ID: `0x0f8ef3cc906ba7ba94a44724738df44bdd5f73e59e40c9c8b4ff8569e349643c`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `64631 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/d2441973-adaf-4d39-bc5a-0fa862aa4c29.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559690`
- Selected condition: `0x0f8ef3cc906ba7ba94a44724738df44bdd5f73e59e40c9c8b4ff8569e349643c`
- Selected question: Will Kim Kardashian win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Kim Kardashian, 2028 Democratic presidential nomination, 2028 Democratic primary, Democratic Party nominee 2028, US presidential election 2028`
- Queries:
  - Kim Kardashian 2028 Democratic presidential nomination
  - Kim Kardashian running for president 2028
  - 2028 Democratic primary candidates Kim Kardashian
  - 2028 Democratic Party presidential nominee odds
  - Will Kim Kardashian run for president 2028

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Kim Kardashian 2028 Democratic presidential nomination | 10 | 39 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(1) |
| Kim Kardashian running for president 2028 | 10 | 46 | news:ok(15), reddit:ok(6), truth_social:ok(25), x:ok(1) |
| 2028 Democratic primary candidates Kim Kardashian | 10 | 29 | news:ok(6), reddit:ok(0), truth_social:ok(25), x:timed_out(0) |
| 2028 Democratic Party presidential nominee odds | 10 | 66 | news:ok(15), reddit:ok(9), truth_social:ok(25), x:ok(20) |

### Evidence Quality
- Results: `40` total, `40` dated, `24` fresh within 7d, `27` recent within 30d, `3` older than 365d, `0` missing dates
- Time range: `2022-10-19T23:08:12+00:00` to `2026-07-02T18:20:51+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=1, market_data_or_odds=9, aggregator=2, social=6, unknown_or_secondary=22`
- Top publishers: `truthsocial.com=22, x.com=7, CryptoSlate=2, DeFi Rate=2, reddit.com=2, Covers.com=1, Federal News Network=1, The New York Times=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-07-02T18:20:51Z | 2028 Democratic Presidential Primary: Latest Polls - The New York Times | https://news.google.com/rss/articles/CBMijwFBVV95cUxPSUg2TUVZbERhNXlwUVNleEdVNkg5Q1ZLeGlCdzFtREVyYk5LNTF1b3QyNmFkZ1hRVGttMWM0SGczeXFLRU5OMWFNZHU2eXNtdml4NzRza2Vtd1Q4YWw0aUlvOWdOdTJoalhyWmpPNm1ZOEhaRnVtaGlWclo2U3NleWxBVjJNY29ocHB5ZTJfWQ?oc=5 |
| news | Federal News Network | market_data_or_odds | 2026-06-30T07:00:00Z | Democratic Presidential Nominee Odds for 2028 - Federal News Network | https://news.google.com/rss/articles/CBMiiAFBVV95cUxPbUZ3RVgyVnY4eDhtVWZsUy1BU2QtTEE0U1FhZUFNaTBYOVpOSnN0LXpmYVFEODlXdF9lS2J0UWFmY1ZucWpveWJwSlhuNG1CZERsaVhYVUwwLWFrNlRHbzlZbGlsS19ya1J0eDJuVEhWalBEb0dxYi04NWpBYXVBekZWa25TU1dB?oc=5 |
| news | CryptoSlate | market_data_or_odds | 2026-06-27T05:39:00Z | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| news | CryptoSlate | market_data_or_odds | 2026-06-27T05:39:00Z | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-02T13:23:28Z | How about this? Micron, a GREAT American Company, announced that they are putting in 250 Million Dollars into the Trump ... | https://truthsocial.com/@realDonaldTrump/posts/116850596821921968 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-02T00:57:11Z | Breitbart's @jonkahnmusic wrote the #1 song, "Fighter,” and now he and Michael Farren have an incredible new song for Am... | https://truthsocial.com/@realDonaldTrump/posts/116847662330084420 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-01T16:56:26Z | How the Republican Senate is not firing the Parliamentarian, who was appointed by Radical Left Senator Harry Reid, and B... | https://truthsocial.com/@realDonaldTrump/posts/116845771905594037 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T23:34:29Z | I just spoke with Governor Brian Kemp, and informed him that the Great State of Georgia has been approved to be given $3... | https://truthsocial.com/@realDonaldTrump/posts/116841674801545467 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0010`
- Confidence: `0.5800`
- Edge: `-0.0055`
- Reasoning: Kim Kardashian has no visible mainstream Democratic campaign, governing record, or polling evidence supporting a plausible path to the 2028 Democratic nomination. However, the market YES price is already extremely low, and buying NO at 0.9935 offers at most about 0.65 percentage points of theoretical upside before fees/slippage, far below the required conservative edge. The evidence is mostly pre-event polling/odds roundups and irrelevant social posts, not decisive post-event information.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.001,
  "market_probability": 0.0065,
  "edge": -0.0055,
  "confidence": 0.58,
  "reasoning": "Kim Kardashian has no visible mainstream Democratic campaign, governing record, or polling evidence supporting a plausible path to the 2028 Democratic nomination. However, the market YES price is already extremely low, and buying NO at 0.9935 offers at most about 0.65 percentage points of theoretical upside before fees/slippage, far below the required conservative edge. The evidence is mostly pre-event polling/odds roundups and irrelevant social posts, not decisive post-event information.",
  "timeline_summary": "Newest relevant items are July 2026 polling/odds references for the 2028 Democratic primary, all pre-event. No decisive evidence shows Kardashian entering, polling competitively, or gaining institutional support; the nomination remains years away.",
  "source_quality": "weak",
  "confidence_cap_reason": "Mostly aggregators/odds roundups and non-relevant social posts; no decisive official or high-quality source directly addressing Kardashian's candidacy.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "2028 Democratic Presidential Primary: Latest Polls - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMijwFBVV95cUxPSUg2TUVZbERhNXlwUVNleEdVNkg5Q1ZLeGlCdzFtREVyYk5LNTF1b3QyNmFkZ1hRVGttMWM0SGczeXFLRU5OMWFNZHU2eXNtdml4NzRza2Vtd1Q4YWw0aUlvOWdOdTJoalhyWmpPNm1ZOEhaRnVtaGlWclo2U3NleWxBVjJNY29ocHB5ZTJfWQ?oc=5",
      "summary": "Major-source polling reference for the 2028 Democratic primary; no provided evidence indicates Kardashian is a serious contender."
    },
    {
      "source": "news",
      "title": "Democratic Presidential Nominee Odds for 2028 - Federal News Network",
      "url": "https://news.google.com/rss/articles/CBMiiAFBVV95cUxPbUZ3RVgyVnY4eDhtVWZsUy1BU2QtTEE0U1FhZUFNaTBYOVpOSnN0LXpmYVFEODlXdF9lS2J0UWFmY1ZucWpveWJwSlhuNG1CZERsaVhYVUwwLWFrNlRHbzlZbGlsS19ya1J0eDJuVE...
```

## 39. Will Phil Murphy win the 2028 Democratic presidential nomination?

- Top market ID: `559680`
- Condition ID: `0x29283b56d3eec6d1d89fff51793d9d2e01579d2379b1d3e9ebda175d3561e809`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `82527 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/898190b9-065d-4f95-adab-c7f29d23c282.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559680`
- Selected condition: `0x29283b56d3eec6d1d89fff51793d9d2e01579d2379b1d3e9ebda175d3561e809`
- Selected question: Will Phil Murphy win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Phil Murphy, 2028 Democratic presidential nomination, 2028 Democratic primary, Democratic presidential nominee 2028, New Jersey governor`
- Queries:
  - Phil Murphy 2028 Democratic presidential nomination
  - Phil Murphy 2028 presidential campaign
  - 2028 Democratic primary Phil Murphy
  - 2028 Democratic presidential nominee odds Phil Murphy
  - Phil Murphy New Jersey governor presidential ambitions 2028

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Phil Murphy 2028 Democratic presidential nomination | 10 | 40 | news:ok(15), reddit:ok(1), truth_social:ok(25), x:ok(1) |
| Phil Murphy 2028 presidential campaign | 10 | 38 | news:ok(15), reddit:ok(1), truth_social:ok(25), x:ok(1) |
| 2028 Democratic primary Phil Murphy | 10 | 56 | news:ok(15), reddit:ok(6), truth_social:ok(25), x:ok(14) |
| 2028 Democratic presidential nominee odds Phil Murphy | 10 | 37 | news:ok(15), reddit:ok(1), truth_social:ok(25), x:timed_out(0) |

### Evidence Quality
- Results: `40` total, `40` dated, `20` fresh within 7d, `21` recent within 30d, `2` older than 365d, `0` missing dates
- Time range: `2025-01-20T21:57:42+00:00` to `2026-07-01T23:53:49+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=1, market_data_or_odds=3, aggregator=5, social=11, unknown_or_secondary=20`
- Top publishers: `truthsocial.com=20, x.com=11, facebook.com=3, American Samoa 60 Delegates, Alabama Results Voided, Phil Murphy, and Muara Healey drops out, endorses Andy Beshear=1, Axios=1, CryptoSlate=1, DeFi Rate=1, Time Magazine=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | CryptoSlate | market_data_or_odds | 2026-06-27T05:39:00Z | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T01:26:01Z | I am pleased to announce the nomination of Jason Manion to the United States Sentencing Commission. Jason is General Cou... | https://truthsocial.com/@realDonaldTrump/posts/116836451044750555 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T01:26:01Z | I am pleased to announce the nomination of Jason Manion to the United States Sentencing Commission. Jason is General Cou... | https://truthsocial.com/@realDonaldTrump/posts/116836451044750555 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-29T18:40:01Z | Today’s Historic Slaughter Decision by the Supreme Court is the Greatest Increase in Presidential Power in the last 100 ... | https://truthsocial.com/@realDonaldTrump/posts/116834854601794123 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-29T15:24:48Z | To show the importance of the Slaughter Case, 90 years of precedent has been COMPLETELY AND UNEQUIVOCALLY OVERRULED, gre... | https://truthsocial.com/@realDonaldTrump/posts/116834086981971752 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-29T14:51:10Z | BIG WIN just moments ago at the Supreme Court, in the Slaughter Case, confirming Presidential Power in our Country to re... | https://truthsocial.com/@realDonaldTrump/posts/116833954690924756 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T01:24:14Z | I am pleased to announce the nomination of Judge John Cronan to the United States Sentencing Commission. Judge Cronan is... | https://truthsocial.com/@realDonaldTrump/posts/116836444022478348 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T01:23:35Z | I am pleased to announce the nomination of Justice Gregory Cook to serve as a Judge on the U.S. District Court for the N... | https://truthsocial.com/@realDonaldTrump/posts/116836441513735171 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0050`
- Confidence: `0.5500`
- Edge: `-0.0015`
- Reasoning: Phil Murphy appears to be a very long-shot but nonzero 2028 Democratic nomination candidate. The available evidence shows only that he has not ruled out running and that he registers around 1% in at least one early poll, far behind better-known contenders such as Kamala Harris, Gavin Newsom, Pete Buttigieg, AOC, Josh Shapiro, and Cory Booker. The market price of 0.65% is broadly consistent with a fringe-but-possible candidacy. There is no conservative trading edge: YES is not meaningfully underpriced, and NO at 99.35% offers too little upside relative to residual tail risk.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.005,
  "market_probability": 0.0065,
  "edge": -0.0015,
  "confidence": 0.55,
  "reasoning": "Phil Murphy appears to be a very long-shot but nonzero 2028 Democratic nomination candidate. The available evidence shows only that he has not ruled out running and that he registers around 1% in at least one early poll, far behind better-known contenders such as Kamala Harris, Gavin Newsom, Pete Buttigieg, AOC, Josh Shapiro, and Cory Booker. The market price of 0.65% is broadly consistent with a fringe-but-possible candidacy. There is no conservative trading edge: YES is not meaningfully underpriced, and NO at 99.35% offers too little upside relative to residual tail risk.",
  "timeline_summary": "Newest relevant evidence is pre-event polling/speculation from May-June 2026, well before the 2028 Democratic nomination. No post-event or decisive campaign-launch evidence exists. Murphy has reportedly left the door open, but current polling places him at about 1% and behind many higher-profile Democrats.",
  "source_quality": "weak",
  "confidence_cap_reason": "Evidence is mostly aggregators and social posts, with no official campaign announcement or high-quality decisive reporting.",
  "supporting_evidence": [
    {
      "source": "x",
      "title": "McLaughlin poll | 5/12-5/18 LV 2028 Democratic US presidential primary",
      "url": "https://x.com/PollTracker2024/status/2058278952255590414",
      "summary": "Poll lists Phil Murphy at 1% in the 2028 Democratic primary field, indicating minimal but nonzero support."
    },
    {
      "source": "x",
      "title": "Phil Murphy leaves the door open to a 2028 presidential campaign",
      "url": "https://x.com/ResisttheMS/status/2000590421412794794",
      "summary": "Murphy reportedly said he has not taken a 2028 presidential run off the table, supporting some chance of candidacy."
    }
  ],
  "opposing_evidence": [
    {
      "source": "x",
      "title": "SHOCK POLL: Kamala Ha...
```

## 40. Will MrBeast win the 2028 Democratic presidential nomination?

- Top market ID: `559685`
- Condition ID: `0xc44edcfdedb422bae8ff1803e2178d1ee025fc41efd81400ccbede709e018841`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `71643 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/e456e9ba-099a-4689-bb7f-8de76857ba59.json`

### Market Selection
- Selected ID: `559685`
- Selected condition: `0xc44edcfdedb422bae8ff1803e2178d1ee025fc41efd81400ccbede709e018841`
- Selected question: Will MrBeast win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `MrBeast, Jimmy Donaldson, 2028 Democratic presidential nomination, 2028 U.S. presidential election, Democratic Party nominee`
- Queries:
  - MrBeast 2028 Democratic presidential nomination
  - Jimmy Donaldson presidential run 2028
  - MrBeast running for president 2028
  - 2028 Democratic presidential candidates MrBeast
  - Jimmy Donaldson political ambitions president

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| MrBeast 2028 Democratic presidential nomination | 10 | 33 | news:ok(9), reddit:ok(1), truth_social:ok(25), x:timed_out(0) |
| Jimmy Donaldson presidential run 2028 | 10 | 28 | news:ok(5), reddit:ok(0), truth_social:ok(25), x:ok(1) |
| MrBeast running for president 2028 | 10 | 43 | news:ok(15), reddit:ok(3), truth_social:ok(25), x:timed_out(0) |
| 2028 Democratic presidential candidates MrBeast | 10 | 34 | news:ok(11), reddit:ok(0), truth_social:ok(25), x:ok(2) |

### Evidence Quality
- Results: `40` total, `40` dated, `33` fresh within 7d, `34` recent within 30d, `1` older than 365d, `0` missing dates
- Time range: `2024-07-10T07:00:00+00:00` to `2026-07-02T13:23:28+00:00`
- Best source tier: `market_data_or_odds`
- Source tiers: `market_data_or_odds=5, aggregator=3, social=1, unknown_or_secondary=31`
- Top publishers: `truthsocial.com=31, CryptoSlate=2, DeFi Rate=2, x.com=2, Business Insider=1, Yahoo=1, news.meaww.com=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | CryptoSlate | market_data_or_odds | 2026-06-27T05:39:00Z | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| news | CryptoSlate | market_data_or_odds | 2026-06-27T05:39:00Z | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| news | Yahoo | aggregator | 2026-06-30T01:54:49Z | Late-night host in stunning admission to Vance about 2028 race, Dems: ‘Jew hating’ - Yahoo | https://news.google.com/rss/articles/CBMinwFBVV95cUxON2ljU29IZE1oMG9CNVd1V1dKVlduUnN2M3dDX0w2STV5cXNGQlR3QW95YmNkQ28ycE9TMTJfdnJ5Sksya1NPaUZuc045RW8yb2s5MXJmTFlpNkh1NTJ3cDA5TXRaNXpydVVpdjhiREJRZ3doVGZiOHBIUHU0bFYzU055OVZLZE52UnE5ajI2RXphU3BfX1BFcmhuOUVDWmc?oc=5 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-02T13:23:28Z | How about this? Micron, a GREAT American Company, announced that they are putting in 250 Million Dollars into the Trump ... | https://truthsocial.com/@realDonaldTrump/posts/116850596821921968 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-02T00:57:11Z | Breitbart's @jonkahnmusic wrote the #1 song, "Fighter,” and now he and Michael Farren have an incredible new song for Am... | https://truthsocial.com/@realDonaldTrump/posts/116847662330084420 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-01T16:56:26Z | How the Republican Senate is not firing the Parliamentarian, who was appointed by Radical Left Senator Harry Reid, and B... | https://truthsocial.com/@realDonaldTrump/posts/116845771905594037 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T23:34:29Z | I just spoke with Governor Brian Kemp, and informed him that the Great State of Georgia has been approved to be given $3... | https://truthsocial.com/@realDonaldTrump/posts/116841674801545467 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T23:29:12Z | I am pleased to announce that the Great State of Michigan has been approved to be given $32.1 Million Dollars in its Dis... | https://truthsocial.com/@realDonaldTrump/posts/116841654008131501 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0010`
- Confidence: `0.6000`
- Edge: `-0.0065`
- Reasoning: MrBeast winning the 2028 Democratic presidential nomination is extremely unlikely, and he appears constitutionally ineligible for the presidency in 2028 due to age. However, the market already prices YES at only 0.75%, so even a near-zero probability estimate creates only a tiny NO edge, far below the 8 percentage point threshold required for a conservative trade. The provided evidence is mostly weak, aggregator, social, or irrelevant material, so capital preservation favors no trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.001,
  "market_probability": 0.0075,
  "edge": 0.0065,
  "confidence": 0.6,
  "reasoning": "MrBeast winning the 2028 Democratic presidential nomination is extremely unlikely, and he appears constitutionally ineligible for the presidency in 2028 due to age. However, the market already prices YES at only 0.75%, so even a near-zero probability estimate creates only a tiny NO edge, far below the 8 percentage point threshold required for a conservative trade. The provided evidence is mostly weak, aggregator, social, or irrelevant material, so capital preservation favors no trade.",
  "timeline_summary": "No decisive post-event evidence exists because the 2028 nomination is far in the future. The only relevant item is a recent prediction-market/odds aggregator article from 2026-06-27, which is pre-event and not decisive.",
  "source_quality": "weak",
  "confidence_cap_reason": "Evidence is mostly aggregator/social/irrelevant sources; no high-quality current source establishes a candidacy or nomination path.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate",
      "url": "https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5",
      "summary": "Recent odds/prediction-market roundup, but only an aggregator-style source and not decisive evidence of MrBeast having a viable nomination path."
    }
  ],
  "opposing_evidence": [
    {
      "source": "news",
      "title": "Late-night host in stunning admission to Vance about 2028 race, Dems: ‘Jew hating’ - Yahoo",
      "url": "https://news.google.com/rss/articles/CBMinwFBVV95cUxON2ljU29IZE1oMG9CNVd1V1dKVlduUnN2M3dDX0w2STV5cXNGQlR3QW95YmNkQ28ycE9TMTJfdnJ5Sksya1NPaUZuc045RW8yb2s5MXJmTFlpNkh1NTJ3cDA5TXRaNXpydVVpd...
```

## 41. Will the U.S. invade Iran before 2027?

- Top market ID: `665374`
- Condition ID: `0x5db999fad322cea2914535aae5517060c3f80ad6d8c0231cde2124a434d16846`
- YES/NO price: `0.1350` / `0.8650`
- Duration: `63211 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/b4ef6e36-75e5-4354-bf92-c2d3a3034ab1.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `665374`
- Selected condition: `0x5db999fad322cea2914535aae5517060c3f80ad6d8c0231cde2124a434d16846`
- Selected question: Will the U.S. invade Iran before 2027?
- Matches top market: `true`

### Search Plan
- Keywords: `U.S. invasion of Iran, Iran conflict, U.S.-Iran war, military action against Iran, before 2027, 2026 deadline, Middle East escalation`
- Queries:
  - U.S. invade Iran before 2027 prediction market
  - Will the United States invade Iran by 2026
  - U.S. military action against Iran prediction market
  - U.S.-Iran war before 2027 odds
  - Iran conflict escalation U.S. invasion 2026

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| U.S. invade Iran before 2027 prediction market | 10 | 44 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(4) |
| Will the United States invade Iran by 2026 | 10 | 79 | news:ok(15), reddit:ok(20), truth_social:ok(25), x:ok(20) |
| U.S. military action against Iran prediction market | 10 | 79 | news:ok(16), reddit:ok(20), truth_social:ok(25), x:ok(20) |
| U.S.-Iran war before 2027 odds | 10 | 74 | news:ok(15), reddit:ok(20), truth_social:ok(25), x:ok(20) |

### Evidence Quality
- Results: `40` total, `40` dated, `31` fresh within 7d, `33` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-02-20T03:08:00+00:00` to `2026-07-03T01:57:13+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=1, market_data_or_odds=6, aggregator=6, social=3, unknown_or_secondary=24`
- Top publishers: `truthsocial.com=24, Crypto Briefing=5, x.com=5, Bitget=1, CBS News=1, Council on Foreign Relations=1, Cronkite News=1, Fortune=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | CBS News | wire_or_major | 2026-06-28T23:00:13Z | Online prediction market traders make millions betting on U.S. military operations - CBS News | https://news.google.com/rss/articles/CBMi0gFBVV95cUxOSnNjUkNWYWNNd1U0UnA2cTdrN190UlZBV0VyekRWVUlkUUZvdDFWMEV5bHJiczR6a3NtWDVCdllab3dHS1ZFQ1NORzlqOUNROXR3RVo1WUxxYlNMX0hMMnh1LWxYNUlrSzM1cE9uSVVfQVFGbWoyX1U1UTlrOUlJencxUENlckM2NHRNYTg3d3NOczcwbkYxaFYzQW05S0l6MmdYc21QYklWUy1rZmxyYV9pQ1ZETjZUdTdEN3VwV3Z0bGx0S29HdmJxM1BqMl9GalE?oc=5 |
| news | Crypto Briefing | market_data_or_odds | 2026-06-30T16:10:47Z | Polymarket highlights risks of US military action in Iran ahead of 2027 - Crypto Briefing | https://news.google.com/rss/articles/CBMic0FVX3lxTE1fdWFlZXpTNURpN0tBZnZVeHdZcEVsRW9vUjU3cmw3OW1pT2gweWVJR0p1QWlTODBsZFlaYUQ5M1M3d2JQYUVMWDVZdFVtVDFtYVByNlctLUlHeXdYMzM2d09IajZRMnZ3Q21CRGtZVklXRUk?oc=5 |
| news | Crypto Briefing | market_data_or_odds | 2026-06-30T16:10:47Z | Polymarket highlights risks of US military action in Iran ahead of 2027 - Crypto Briefing | https://news.google.com/rss/articles/CBMic0FVX3lxTE1fdWFlZXpTNURpN0tBZnZVeHdZcEVsRW9vUjU3cmw3OW1pT2gweWVJR0p1QWlTODBsZFlaYUQ5M1M3d2JQYUVMWDVZdFVtVDFtYVByNlctLUlHeXdYMzM2d09IajZRMnZ3Q21CRGtZVklXRUk?oc=5 |
| news | Crypto Briefing | market_data_or_odds | 2026-06-30T16:10:47Z | Polymarket highlights risks of US military action in Iran ahead of 2027 - Crypto Briefing | https://news.google.com/rss/articles/CBMic0FVX3lxTE1fdWFlZXpTNURpN0tBZnZVeHdZcEVsRW9vUjU3cmw3OW1pT2gweWVJR0p1QWlTODBsZFlaYUQ5M1M3d2JQYUVMWDVZdFVtVDFtYVByNlctLUlHeXdYMzM2d09IajZRMnZ3Q21CRGtZVklXRUk?oc=5 |
| news | Crypto Briefing | aggregator | 2026-07-01T05:19:29Z | Trump considers military action against Iran, hesitates for nuclear talks: report - Crypto Briefing | https://news.google.com/rss/articles/CBMiqwFBVV95cUxNX2RYNmpVdGRZMkNRdjMtVGRacGtsVEI2UUJJSDNfUms1c2dDWW8zM3BCUlB4a0VxZnA4SWtGVXBFYjZYdDIxSnR6aW9ER0RDYnF4TWpRTC1kYkVLRmlFTzJfOVowVjRSU3kwd0twOWtoZWdFV2ZJSGMxWE9ZRC12YjRCb29Nb1ZYc1hDS3RSMGpYVWZZcHFtTFdUeVlLUG54VGhwMEpfT0lTSkE?oc=5 |
| news | Crypto Briefing | aggregator | 2026-07-02T10:15:20Z | CENTCOM mulls moving US bases to Israel’s Negev after Iran attacks - Crypto Briefing | https://news.google.com/rss/articles/CBMimAFBVV95cUxQSjgwdzY0eTRORFVXLVZOQTVmbTFQWGx0ZEdPWTlsSEhnUEJoRWxtbWJYSjdFbTUxOURsb2gwUEpIZlkzV01rZHY2SnFBc2xHYUIxRWs0dUdQTmQ0Q2ppTkRHV0FYVk1wbWlXelVVRTUyMU9ORmQ2M3hHekZOTHRlRUl6YUxoX2hVc21Ed2xHMlI5SHY3M1RsTA?oc=5 |
| x | x.com | social | 2026-06-30T16:52:00Z | 🚨 SOMEONE MAY BE TRADING THE NEXT U.S. WAR BEFORE IT HAPPENS.  More than $39 million has already been traded on Polymar | https://x.com/slem1337/status/2072000311959462400 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-02T12:02:47Z | The United States spends more money on NATO than any other country, by far, to protect them, without getting any benefit... | https://truthsocial.com/@realDonaldTrump/posts/116850279579552155 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.1200`
- Confidence: `0.5600`
- Edge: `-0.0150`
- Reasoning: The market appears to require a narrow resolution condition: an offensive U.S. operation that results in U.S. forces taking control of Iranian territory before 2027. The available evidence points to elevated U.S.-Iran tensions, possible military planning, prior/ongoing conflict framing, and market chatter, but does not provide high-quality confirmation of an actual or imminent territorial invasion. The current YES price near 13.5% is close to a reasonable estimate for the remaining risk, and source quality is too weak/noisy for a capital-preservation trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.12,
  "market_probability": 0.135,
  "edge": -0.015,
  "confidence": 0.56,
  "reasoning": "The market appears to require a narrow resolution condition: an offensive U.S. operation that results in U.S. forces taking control of Iranian territory before 2027. The available evidence points to elevated U.S.-Iran tensions, possible military planning, prior/ongoing conflict framing, and market chatter, but does not provide high-quality confirmation of an actual or imminent territorial invasion. The current YES price near 13.5% is close to a reasonable estimate for the remaining risk, and source quality is too weak/noisy for a capital-preservation trade.",
  "timeline_summary": "Newest relevant items are July 1-2 aggregator/social/secondary reports about possible military action, base relocation discussions, and market activity; these are pre-event or indirect signals, not post-event confirmation of a U.S. invasion or territorial control. No recent official or major-source evidence decisively establishes that the market condition has occurred or is imminent.",
  "source_quality": "weak",
  "confidence_cap_reason": "Evidence is mostly aggregators, social posts, and secondary sources; no decisive official or high-quality post-event source.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Trump considers military action against Iran, hesitates for nuclear talks: report - Crypto Briefing",
      "url": "https://news.google.com/rss/articles/CBMiqwFBVV95cUxNX2RYNmpVdGRZMkNRdjMtVGRacGtsVEI2UUJJSDNfUms1c2dDWW8zM3BCUlB4a0VxZnA4SWtGVXBFYjZYdDIxSnR6aW9ER0RDYnF4TWpRTC1kYkVLRmlFTzJfOVowVjRSU3kwd0twOWtoZWdFV2ZJSGMxWE9ZRC12YjRCb29Nb1ZYc1hDS3RSMGpYVWZZcHFtTFdUeVlLUG54VGhwMEpfT0lTSkE?oc=5",
      "summary": "Suggests the administration is considering military action, but also hesitating for nuclear talks; this supports elevated risk but is not decisive and comes from an aggregator/crypto outlet."
    },
    {
      "sour...
```

## 42. Will Zohran Mamdani win the 2028 Democratic presidential nomination?

- Top market ID: `559671`
- Condition ID: `0x3535fb2f4aef6619dde8b367cb5e5d209526bb496d5d9778428c58a0252435e3`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `74210 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/faff7e4e-ecd6-44b9-9610-3e06bd90b1b1.json`

### Market Selection
- Selected ID: `559671`
- Selected condition: `0x3535fb2f4aef6619dde8b367cb5e5d209526bb496d5d9778428c58a0252435e3`
- Selected question: Will Zohran Mamdani win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Zohran Mamdani, 2028 Democratic presidential nomination, Democratic Party primaries 2028, 2028 U.S. presidential election, Democratic nominee 2028`
- Queries:
  - Zohran Mamdani 2028 Democratic presidential nomination
  - Zohran Mamdani presidential campaign 2028
  - 2028 Democratic presidential primary candidates Zohran Mamdani
  - Democratic nominee 2028 odds Zohran Mamdani
  - Zohran Mamdani 2028 election speculation

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Zohran Mamdani 2028 Democratic presidential nomination | 10 | 62 | news:ok(25), reddit:ok(0), truth_social:ok(25), x:ok(16) |
| Democratic nominee 2028 odds Zohran Mamdani | 10 | 37 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(1) |

### Evidence Quality
- Results: `20` total, `20` dated, `12` fresh within 7d, `14` recent within 30d, `1` older than 365d, `0` missing dates
- Time range: `2025-07-01T23:57:00+00:00` to `2026-07-02T19:03:05+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=2, market_data_or_odds=2, aggregator=9, social=3, unknown_or_secondary=4`
- Top publishers: `x.com=5, truthsocial.com=4, Newsweek=2, Blavity News=1, SILive.com=1, The American Bazaar=1, The Coloradoan=1, The Free Press=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The Guardian | wire_or_major | 2026-06-29T14:47:00Z | Will the Mamdani effect make 2028 the year of the leftwing president? - The Guardian | https://news.google.com/rss/articles/CBMipAFBVV95cUxNU0ZvVFRhNXJHZ2E2ejVjaXpyLXJaSmJNaVVBejZzam16M2N0cGJQSVQyeEdBQ0NoeTBrMzhWNnpjVVUySW1PY0hJWDh4WDFsYVZJVFNrMHE1czZmWDRtZURNUndlamVRc0g4UHlBc0NZdER4dm1JX1NLb2NqcmhhdXJGSDVzT1RkV3VBUVNNT0NNeDFrdmhQTXhDQVVvS0U1Vi1nMg?oc=5 |
| news | Blavity News | aggregator | 2026-07-02T19:03:05Z | Kamala Harris' Meetings With Mamdani, Pro-Palestinian Activists Fuel Speculation Of 2028 Presidential Run - Blavity News | https://news.google.com/rss/articles/CBMiiAFBVV95cUxQMjJCNXFRSVJzV0trSGptczRhUi1od0lXQnBfN09pU1UwZDVNcF9rdWstR3dzMm9WdzFSVk0tQXVpblJTWU5tQTYzdnR2eU9qcjl0VHRvekVFV1FDYUh3SFFvVnR6aXdDdEllMDVFSnJOdFd6S3ZsSDB3dTZfT2J5TmdvZjNrS2Nv?oc=5 |
| news | The American Bazaar | aggregator | 2026-07-02T16:54:24Z | Kamala Harris holds talks with Zohran Mamdani ahead of possible 2028 run - The American Bazaar | https://news.google.com/rss/articles/CBMiuAFBVV95cUxNNW4zYW1idFQ1WVNzeXc2UV9KUmM0eFlRYlJ4dGVnSkRaOXNIclpkSTE0dnZTSmlSMTRESHhSc1p3Q2NvZ0R4UzE4eURSM3JfSVFBR2VhSjlVUmVLUmtjdzhkSXdaZWk3SlJhcTQzcHkxY3RxRG14cHViVFBQYlp1UmJmNDJKRjRIM3cyb05hcmNJcDJqVWI5b181Nlh1QzJhNi0yMGlLYjNqd1ZlbjZ3X1RiNkttZzk0?oc=5 |
| news | SILive.com | aggregator | 2026-07-02T13:46:00Z | Re-branding? Dem 2028 frontrunner calls Mamdani in bid to appeal to younger voters - SILive.com | https://news.google.com/rss/articles/CBMixAFBVV95cUxOcGkydFFMdUVHQ3FJemw3cUZGQ1dCeGpja3FtVXR0akVtRThNNENzTTYwU0lna2RUWVF6aEU1eEV5UnRSTEZHZ3JLZmgxMFBOV2F2OHhJMjU4VHBKZkVnTE02cDd5Q1VrMHlKUFBfeDE0bU5MT3ZkS3VnQTVsb0MtdTZTVGFXWW16MnN6eTFEcGVORXBCcXJudkF1X0NEck9LWlVEdGxhR2p1S3dDdVJMOF94SldSb29idlhqWkFXNURQT21R0gHYAUFVX3lxTFAyWGoxUzh4V1E1aEJrTTREcUJ0T2xyeGhxVEtQdjFtQTlFUC1zeFdRTFNKT0tEWGRuVTFEaWZsaFRPblJZRFZyRl8xN3E0bWJQdHhCVnNlc09oMFVTMm9KYlFQZFhzanhuUHRtc2RtY2Z3UGZ5TFpncHJEaDY1UDVYcTRMUk1zUk9jTGN3Zk1ubWlXVTFleHMzQUZoV2xuYnd2ZWZoZmxpMGtXSGdtMnh0TXpCOW1hZ21pUmlqSThTQ3BuRWVYSUZDbTJDc2tXM0JoRXdEc0hqVg?oc=5 |
| news | The Times of Israel | aggregator | 2026-07-01T20:10:00Z | Report: Harris calls Mamdani, meets pro-Palestinian activists as she weighs 2028 bid - The Times of Israel | https://news.google.com/rss/articles/CBMiswFBVV95cUxNNGdRMXNrS2N1VzVEZlFCZnhUNFNfcmV4TzNrS09rS1lCZVZRVWZPSjNaWEVaTHNjYjNHR1VZampVUEFhMl9sRG8zQlAzcllsa0ZGTENnUUxiUUdTMVF0U3NPOFh1c3BMSG5OdFFITVBIaGhoWVoxZFZSMnNCNzNna3VnbDBfVEtoZWZmRU0xaEhTVjQ2NGozTVFTV24za2tJS3RTSG96RzYxUEhzX0JPUHR6VdIBuAFBVV95cUxQZ25YcDRqQ3ViREYzMUM1Ym9UalI5ZGI5d3Noa25fc1NyMl9sQ3BlRER3c2RCVVNOc3RKODQ2Vkx1NTRQQTYwdFVRd05LYkdtNDlyRXN3d3F3UWxfMmZRd01BLTJINk9Md2tVcFNWTHlDSk9lblBLN0h6T3p6SWZyZm5vblhmbl9obFcwaUkwR2U2RzVhZ01NR0w4RWdMaGxoTFhMUE1Xck5jbnU3VWRPbXphSTdDTS0w?oc=5 |
| news | Washington Examiner | aggregator | 2026-07-01T20:10:00Z | Mamdani confirms Harris phone call, says she’s been ‘in touch’ as speculation swirls over 2028 White House run - Washing... | https://news.google.com/rss/articles/CBMiogFBVV95cUxPXzJUZDNLc0JuclFCa21lTlJXbHZBY1BISVVGVXR2bUVjSEQtTWZGVmNWZ0JTRl83YUhpc2pqMFllYVRNazRTLXEwdGt3cFR3ZUpBaS1ubHdMb1dGbHZ0NnFYVFl1WXh4MGUxX3BzeDluUF91WmNqT3kwYXB0MVF0b3c0RHM2a1Fjb21pTVFIMmpvRnk3aVFIcW8yUTlkLWxhaEE?oc=5 |
| news | The Free Press | aggregator | 2026-07-01T15:53:50Z | Kamala 2028 Is No Joke - The Free Press | https://news.google.com/rss/articles/CBMiYkFVX3lxTE9QSjdVMm1zeHJvT1VUOGtmbFdtQjRzU2c2Qzk5NUdVM2JTRmlDZVkwYy1pUmZ3SzN6amVmNEdjeVpCM2UwLXhrMk9BdG56RU9MNjB3STMwSmxCb1hhLUhncTFn?oc=5 |
| news | Newsweek | aggregator | 2026-07-01T15:59:00Z | AOC Presidential Chances After JD Vance Makes 2028 Prediction - Newsweek | https://news.google.com/rss/articles/CBMiiwFBVV95cUxNTmU4el9lbUpfYktmaHdpN1pfRVpOYll3TWplT0s1WF9kU0d1Ylh2a19NU1I0ck51N2NEc2UwdjRRamowZXBUbE5pOWxtaVdfLXFHdHZUZEloNFJmWm9vazA0WDJtTXg3OFBkZ2t0NXF4bmZMMWVpcEgyZUpUTDhZTGozLVhsRGVMdkJB?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0010`
- Confidence: `0.6000`
- Edge: `-0.0065`
- Reasoning: Mamdani appears to be an extremely unlikely Democratic presidential nominee. The most important structural issue is that he is widely reported to have been born in Uganda and later naturalized as a U.S. citizen, which creates a major constitutional eligibility barrier for the presidency. The supplied recent evidence mostly shows that Kamala Harris and other Democrats view him as an influential progressive figure, not that he is mounting or likely to win a presidential campaign. Even if the YES price looks high relative to a near-zero estimate, the NO price is already 99.25%, leaving far too little conservative edge after fees, liquidity, and resolution risk. Capital preservation favors no trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.001,
  "market_probability": 0.0075,
  "edge": -0.0065,
  "confidence": 0.6,
  "reasoning": "Mamdani appears to be an extremely unlikely Democratic presidential nominee. The most important structural issue is that he is widely reported to have been born in Uganda and later naturalized as a U.S. citizen, which creates a major constitutional eligibility barrier for the presidency. The supplied recent evidence mostly shows that Kamala Harris and other Democrats view him as an influential progressive figure, not that he is mounting or likely to win a presidential campaign. Even if the YES price looks high relative to a near-zero estimate, the NO price is already 99.25%, leaving far too little conservative edge after fees, liquidity, and resolution risk. Capital preservation favors no trade.",
  "timeline_summary": "Newest evidence from late June to early July 2026 is pre-event speculation about 2028 and Harris outreach to Mamdani/progressive activists. It is not post-event or decisive evidence of a Mamdani presidential campaign, eligibility resolution, or nomination viability.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Evidence is mostly speculative aggregators/social plus a few major-source analyses; market resolves far in the future and tail/legal-resolution risk remains.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Kamala Harris holds talks with Zohran Mamdani ahead of possible 2028 run",
      "url": "https://news.google.com/rss/articles/CBMiuAFBVV95cUxNNW4zYW1idFQ1WVNzeXc2UV9KUmM0eFlRYlJ4dGVnSkRaOXNIclpkSTE0dnZTSmlSMTRESHhSc1p3Q2NvZ0R4UzE4eURSM3JfSVFBR2VhSjlVUmVLUmtjdzhkSXdaZWk3SlJhcTQzcHkxY3RxRG14cHViVFBQYlp1UmJmNDJKRjRIM3cyb05hcmNJcDJqVWI5b181Nlh1QzJhNi0yMGlLYjNqd1ZlbjZ3X1RiNkttZzk0?oc=5",
      "summary": "Recent reports frame Mamdani as someone Harris is courting for progressive credibility, not as the central 2028 nominee."
    },
    {
      "source": "news",
      "tit...
```

## 43. Will Liz Cheney win the 2028 Democratic presidential nomination?

- Top market ID: `559678`
- Condition ID: `0x46dbd48d6bde5b81edb480e0f676a2cdda6c6b592c4d86a9367c7ad5a9870195`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `62636 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/6cde1ba9-484a-442d-8f37-98dd7fa34b2c.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559678`
- Selected condition: `0x46dbd48d6bde5b81edb480e0f676a2cdda6c6b592c4d86a9367c7ad5a9870195`
- Selected question: Will Liz Cheney win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Liz Cheney, 2028 Democratic presidential nomination, 2028 Democratic primaries, Democratic nominee 2028, US presidential election 2028`
- Queries:
  - Liz Cheney 2028 Democratic presidential nomination
  - Will Liz Cheney run as a Democrat in 2028
  - 2028 Democratic presidential primary candidates Liz Cheney
  - Democratic nominee 2028 prediction market Liz Cheney
  - Liz Cheney presidential campaign 2028

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Liz Cheney 2028 Democratic presidential nomination | 10 | 49 | news:ok(15), reddit:ok(19), truth_social:ok(25), x:ok(1) |
| Will Liz Cheney run as a Democrat in 2028 | 10 | 53 | news:ok(15), reddit:ok(17), truth_social:ok(25), x:ok(5) |
| 2028 Democratic presidential primary candidates Liz Cheney | 10 | 49 | news:ok(22), reddit:ok(6), truth_social:ok(25), x:ok(1) |
| Democratic nominee 2028 prediction market Liz Cheney | 10 | 26 | news:ok(5), reddit:ok(0), truth_social:ok(25), x:timed_out(0) |

### Evidence Quality
- Results: `40` total, `40` dated, `28` fresh within 7d, `32` recent within 30d, `4` older than 365d, `0` missing dates
- Time range: `2023-02-02T06:07:32+00:00` to `2026-07-03T01:54:19+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=1, market_data_or_odds=5, social=4, unknown_or_secondary=30`
- Top publishers: `truthsocial.com=31, DeFi Rate=3, reddit.com=2, 12/9 1. Kevin McCarthy to resign from Congress this month. He wants a job in Trump cabinet.=1, CryptoSlate=1, New York Post=1, x.com=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | CryptoSlate | market_data_or_odds | 2026-06-27T05:39:00Z | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| x | x.com | social | 2026-06-27T20:24:00Z | FOX NEWS: Leftist Democrats Are Being Thrown Under the Bus, and Socialists Are in the Driver’s Seat  If people think Mar | https://x.com/JosephEToomey/status/2070966571397533877 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-01T16:19:16Z | BIG NEWS! Micron, a truly GREAT American Company, and one of the “HOTTEST” anywhere in the World, has announced a HISTOR... | https://truthsocial.com/@realDonaldTrump/posts/116845625781087003 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-02T17:48:58Z | Today I am declaring a National Scallops Day to celebrate an action taken by the National Oceanic and Atmospheric Admini... | https://truthsocial.com/@realDonaldTrump/posts/116851640807022172 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-01T23:53:49Z | Just as I promised, Oil Prices are plummeting FAST, and Gas Prices at the pump are dropping too, but not as fast as they... | https://truthsocial.com/@realDonaldTrump/posts/116847413162359390 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T21:39:02Z | BIG NEWS! For the first time ever, the Republican Party will hold a MIDTERM CONVENTION. It will be in Dallas, Texas — On... | https://truthsocial.com/@realDonaldTrump/posts/116841220861327348 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T21:09:31Z | I just spoke with Senator Roger Marshall, and informed him that the Great State of Kansas has been approved to be given ... | https://truthsocial.com/@realDonaldTrump/posts/116841104752414661 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-03T01:54:19Z | I am thrilled to announce the opening of SPIRIT OF ’76 at FREEDOM PLAZA, a new Exhibition in Washington, D.C., honoring ... | https://truthsocial.com/@realDonaldTrump/posts/116853549264630885 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0020`
- Confidence: `0.5800`
- Edge: `-0.0055`
- Reasoning: Liz Cheney winning the 2028 Democratic presidential nomination remains an extremely low-probability outcome, given her Republican identity and lack of evidence that she is a serious Democratic primary contender. However, the market already prices YES below 1%, leaving no meaningful conservative edge. Buying NO at 0.9925 offers only about 0.55 percentage points of estimated edge, far below the required 8-point threshold, and the evidence set is mostly weak, noisy, or irrelevant.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.002,
  "market_probability": 0.0075,
  "edge": -0.0055,
  "confidence": 0.58,
  "reasoning": "Liz Cheney winning the 2028 Democratic presidential nomination remains an extremely low-probability outcome, given her Republican identity and lack of evidence that she is a serious Democratic primary contender. However, the market already prices YES below 1%, leaving no meaningful conservative edge. Buying NO at 0.9925 offers only about 0.55 percentage points of estimated edge, far below the required 8-point threshold, and the evidence set is mostly weak, noisy, or irrelevant.",
  "timeline_summary": "No decisive post-event evidence exists because the 2028 Democratic nomination is still far in the future. The only somewhat relevant item is a June 27, 2026 odds/prediction-market roundup, which is pre-event market-data commentary rather than substantive campaign evidence. Newer items are mostly unrelated Trump/Truth Social posts or partisan social commentary.",
  "source_quality": "weak",
  "confidence_cap_reason": "Evidence is mostly aggregator/social/secondary sources and lacks high-quality reporting on Cheney entering or gaining traction in the Democratic primary.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate",
      "url": "https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5",
      "summary": "Aggregator/market-odds item indicating this is being tracked as a longshot prediction-market outcome, but it provides no decisive evidence that Cheney is a serious Democratic nominee contender."
    },
    {
      "source": "x",
      "title": "FOX NEWS: Leftist Democrats Are Being Thrown Under the Bus, and Socialists Are in the Driver’s Seat",
      "url": "...
```

## 44. Will China invade Taiwan by end of 2026?

- Top market ID: `567621`
- Condition ID: `0xd9fb1184af0064e5e34b129f5b79afa5a17b7e32f2953ab05efed82315fee6d4`
- YES/NO price: `0.0365` / `0.9635`
- Duration: `58846 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/043b2616-7cb5-412c-b50b-fa72f7ad6422.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `567621`
- Selected condition: `0xd9fb1184af0064e5e34b129f5b79afa5a17b7e32f2953ab05efed82315fee6d4`
- Selected question: Will China invade Taiwan by end of 2026?
- Matches top market: `true`

### Search Plan
- Keywords: `China, Taiwan, invasion, cross-strait conflict, end of 2026, 2026`
- Queries:
  - China invade Taiwan by end of 2026 prediction market
  - Will China invade Taiwan before 2027 market
  - China Taiwan invasion 2026 forecast
  - cross-strait conflict Taiwan 2026 prediction market
  - China Taiwan war by 2026 odds

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| China invade Taiwan by end of 2026 prediction market | 10 | 56 | news:ok(15), reddit:ok(6), truth_social:ok(25), x:ok(14) |
| Will China invade Taiwan before 2027 market | 10 | 84 | news:ok(23), reddit:ok(16), truth_social:ok(25), x:ok(20) |
| China Taiwan invasion 2026 forecast | 10 | 63 | news:ok(15), reddit:ok(4), truth_social:ok(25), x:ok(20) |
| cross-strait conflict Taiwan 2026 prediction market | 10 | 46 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(7) |

### Evidence Quality
- Results: `40` total, `40` dated, `23` fresh within 7d, `25` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2025-09-26T06:16:00+00:00` to `2026-07-03T01:57:13+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=1, market_data_or_odds=9, aggregator=6, social=5, unknown_or_secondary=19`
- Top publishers: `truthsocial.com=20, x.com=13, Crypto Briefing=3, Deloitte=1, Eurasia Business News=1, Plataforma Media=1, USNI News=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | Crypto Briefing | aggregator | 2026-07-01T14:21:25Z | China urges US caution on Taiwan amid strategic tensions - Crypto Briefing | https://news.google.com/rss/articles/CBMijAFBVV95cUxNUExtSzd4dVZqeDQxTXNWSXZ6UG1KeXd4cDctRGpVQ1JmSS1sMmdjb1NhalRMUlBtcjNhMk9idXFZd3VZbFIyeW4tZU5zVnMxSjFhOS1oZE1jRl9vMFFwcWEyRWgyRGFwRlUwak9Wb0QxTml4aWxqSFhGanhXbU9oNVpQLVdBa1UtcXd5dw?oc=5 |
| news | Crypto Briefing | aggregator | 2026-07-01T14:21:50Z | China urges US to maintain constructive strategic stability relationship - Crypto Briefing | https://news.google.com/rss/articles/CBMiogFBVV95cUxNVWtNSDhmQ2RqNl9MYlo2c3B1OWJXWmhmNVlVWE9ydk10aVMtcG1kdjNsdWRzWWs0QjFUSXdCQlBCZlpKN01DdzcwN0d6ZVd3V0NxeXVWZlQ4MWVYeFJ5TFhaZ0g0NkJvRFV1OVZGM2ZEVHI5YVFyd2loRE54dzd1dExhVzg2Y0E5MzlkbDJYdU1YX3VYYWg0VC1vMi1aZUNzdGc?oc=5 |
| news | Deloitte | aggregator | 2026-06-30T07:00:00Z | What’s happening this week in economics? - Deloitte | https://news.google.com/rss/articles/CBMingFBVV95cUxNcV9VYnV0R0RPcWN0d2g1SHJIVlNmaVA1TV9nXzRKdVlFcWtSMjQ1T1B0djE4dDNRanZvSVFGX0ZBNUd6cnZkVnAtenFuMnFzdU9zYzg5cFdkTVRxU1F5YVVXVFhVWGdhd2RsTDBkNS1Xcm9ub1FnMFp5NnB3WVBYa3JJa1FVbG5IT0ZRRHphTUhtNThkenVJS1ZrdWNDdw?oc=5 |
| x | x.com | social | 2026-06-28T17:08:00Z | A prediction market at 5.8% is not just a number.  For a market like: Will China invade Taiwan by end of 2026?  You also | https://x.com/alphaboardxyz/status/2071279553511854156 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-03T01:57:13Z | 250 years ago, on the eve of America’s momentous vote for Independence, Caesar Rodney received word that he was urgently... | https://truthsocial.com/@realDonaldTrump/posts/116853560701003246 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T23:11:26Z | Congratulations to Rachel Campos-Duffy on her new book, “All American Patriotism: Celebrating 250 Years of America’s Gre... | https://truthsocial.com/@realDonaldTrump/posts/116841584133441515 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-02T17:48:58Z | Today I am declaring a National Scallops Day to celebrate an action taken by the National Oceanic and Atmospheric Admini... | https://truthsocial.com/@realDonaldTrump/posts/116851640807022172 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T21:39:02Z | BIG NEWS! For the first time ever, the Republican Party will hold a MIDTERM CONVENTION. It will be in Dallas, Texas — On... | https://truthsocial.com/@realDonaldTrump/posts/116841220861327348 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0400`
- Confidence: `0.5500`
- Edge: `0.0035`
- Reasoning: The available evidence shows continued Taiwan Strait tensions and diplomatic signaling, but no high-quality, decisive indication that an invasion is imminent before end-2026. The market price near 3.65% is broadly consistent with a low-probability but high-impact geopolitical tail risk. Any estimated edge is very small and does not meet conservative trading thresholds.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.04,
  "market_probability": 0.0365,
  "edge": 0.0035,
  "confidence": 0.55,
  "reasoning": "The available evidence shows continued Taiwan Strait tensions and diplomatic signaling, but no high-quality, decisive indication that an invasion is imminent before end-2026. The market price near 3.65% is broadly consistent with a low-probability but high-impact geopolitical tail risk. Any estimated edge is very small and does not meet conservative trading thresholds.",
  "timeline_summary": "Recent items from late June and July 2026 are pre-event diplomatic/tension signals, not post-event evidence of an invasion. The newest relevant reports are aggregator-level summaries that China urged U.S. caution and strategic stability; these are not decisive escalation evidence.",
  "source_quality": "weak",
  "confidence_cap_reason": "Evidence is mostly aggregators, social posts, and secondary/irrelevant material; no timely official or major-wire evidence of imminent invasion.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "China urges US caution on Taiwan amid strategic tensions - Crypto Briefing",
      "url": "https://news.google.com/rss/articles/CBMijAFBVV95cUxNUExtSzd4dVZqeDQxTXNWSXZ6UG1KeXd4cDctRGpVQ1JmSS1sMmdjb1NhalRMUlBtcjNhMk9idXFZd3VZbFIyeW4tZU5zVnMxSjFhOS1oZE1jRl9vMFFwcWEyRWgyRGFwRlUwak9Wb0QxTml4aWxqSFhGanhXbU9oNVpQLVdBa1UtcXd5dw?oc=5",
      "summary": "Reports continued strategic tension over Taiwan, but only at an aggregator level and without evidence of operational military action."
    },
    {
      "source": "news",
      "title": "China’s 2026 invasion of Taiwan drives millions in betting site volume - Plataforma Media",
      "url": "https://news.google.com/rss/articles/CBMiogFBVV95cUxPRHB3R0FzYktucl90ck9iMl9lRHRaYl8yUEFrV3psaWVQR3YtLXNUSWk0ZTRRbjRLaF8wRlAzUWdaaEhMU0FwQzRUQzNwcF85R1Nic1VLQVhZaXNoUHh5ODhDRm5hRGgtblpOdXluNThUd2QycjlSTUhDSEpobGVvZjZ1ZU44c1c1a2d4THg2V09UWXVoQXFaRzdCVVdSSUszOUE?oc=...
```

## 45. Will Kim Kardashian win the 2028 US Presidential Election?

- Top market ID: `561254`
- Condition ID: `0x7f695758278e6d4d9e63df862afa88d664d3402a3d26e4d32ae05121cdbddba6`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `70411 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/63aa02f8-0be3-4e1f-aa20-9444123fafd2.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561254`
- Selected condition: `0x7f695758278e6d4d9e63df862afa88d664d3402a3d26e4d32ae05121cdbddba6`
- Selected question: Will Kim Kardashian win the 2028 US Presidential Election?
- Matches top market: `true`

### Search Plan
- Keywords: `Kim Kardashian, 2028 US Presidential Election, 2028 presidential election, US president 2028, celebrity presidential candidates`
- Queries:
  - Kim Kardashian 2028 presidential election
  - Will Kim Kardashian run for president in 2028
  - Kim Kardashian US president 2028
  - 2028 US presidential election candidates Kim Kardashian

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Kim Kardashian 2028 presidential election | 10 | 42 | news:ok(15), reddit:ok(2), truth_social:ok(25), x:ok(1) |
| Will Kim Kardashian run for president in 2028 | 10 | 46 | news:ok(15), reddit:ok(2), truth_social:ok(25), x:ok(4) |
| Kim Kardashian US president 2028 | 10 | 48 | news:ok(15), reddit:ok(4), truth_social:ok(25), x:ok(5) |
| 2028 US presidential election candidates Kim Kardashian | 10 | 40 | news:ok(15), reddit:ok(1), truth_social:ok(25), x:timed_out(0) |

### Evidence Quality
- Results: `40` total, `40` dated, `28` fresh within 7d, `28` recent within 30d, `4` older than 365d, `0` missing dates
- Time range: `2019-09-06T21:58:00+00:00` to `2026-07-02T13:23:28+00:00`
- Best source tier: `market_data_or_odds`
- Source tiers: `market_data_or_odds=5, aggregator=3, social=7, unknown_or_secondary=25`
- Top publishers: `truthsocial.com=25, x.com=6, CryptoSlate=2, DeFi Rate=2, reddit.com=2, Netflix Junkie=1, Newsweek=1, People.com=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | CryptoSlate | market_data_or_odds | 2026-06-30T23:39:00Z | Presidential Election Winner 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMigwFBVV95cUxPZkxlbXBTTHNoQTNEOE9EVTJGTUtMbTEybmxKUldCLTlLQkg1SmFGZndjQXVGUFRGUzV0SzNydDdmSXBQS09XYXYxUjVSY0JxclBkYkVpTGlLS1N4UEloRlZ4QU1Pd2NLRlFSazl5SlE3MGlZVms3X1hyYUkzalNCX3pLQQ?oc=5 |
| news | CryptoSlate | market_data_or_odds | 2026-06-30T23:39:00Z | Presidential Election Winner 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMigwFBVV95cUxPZkxlbXBTTHNoQTNEOE9EVTJGTUtMbTEybmxKUldCLTlLQkg1SmFGZndjQXVGUFRGUzV0SzNydDdmSXBQS09XYXYxUjVSY0JxclBkYkVpTGlLS1N4UEloRlZ4QU1Pd2NLRlFSazl5SlE3MGlZVms3X1hyYUkzalNCX3pLQQ?oc=5 |
| x | x.com | social | 2026-07-01T07:32:00Z | kim kardashian says she’ll be running for the 2028 presidential election:  ‘‘i’m more than just kanye’s ex. i’m a busine | https://x.com/ilyremy9/status/2072221702776373499 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T21:09:31Z | I just spoke with Senator Roger Marshall, and informed him that the Great State of Kansas has been approved to be given ... | https://truthsocial.com/@realDonaldTrump/posts/116841104752414661 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-02T13:23:28Z | How about this? Micron, a GREAT American Company, announced that they are putting in 250 Million Dollars into the Trump ... | https://truthsocial.com/@realDonaldTrump/posts/116850596821921968 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-01T16:19:16Z | BIG NEWS! Micron, a truly GREAT American Company, and one of the “HOTTEST” anywhere in the World, has announced a HISTOR... | https://truthsocial.com/@realDonaldTrump/posts/116845625781087003 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T23:11:26Z | Congratulations to Rachel Campos-Duffy on her new book, “All American Patriotism: Celebrating 250 Years of America’s Gre... | https://truthsocial.com/@realDonaldTrump/posts/116841584133441515 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T23:34:29Z | I just spoke with Governor Brian Kemp, and informed him that the Great State of Georgia has been approved to be given $3... | https://truthsocial.com/@realDonaldTrump/posts/116841674801545467 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0010`
- Confidence: `0.5500`
- Edge: `-0.0055`
- Reasoning: Kim Kardashian winning the 2028 U.S. presidential election remains an extremely remote outcome. The only recent claim that she is running appears to be social-media chatter, while the rest of the relevant evidence is low-quality odds/aggregator material or an older fact-check article. Even if she announced or explored a run, winning a major-party nomination and then the general election would require a large, currently unsupported political shift. However, the NO price is already 0.9935, leaving too little conservative edge to justify buying NO, and YES is not supported by credible evidence.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.001,
  "market_probability": 0.0065,
  "edge": -0.0055,
  "confidence": 0.55,
  "reasoning": "Kim Kardashian winning the 2028 U.S. presidential election remains an extremely remote outcome. The only recent claim that she is running appears to be social-media chatter, while the rest of the relevant evidence is low-quality odds/aggregator material or an older fact-check article. Even if she announced or explored a run, winning a major-party nomination and then the general election would require a large, currently unsupported political shift. However, the NO price is already 0.9935, leaving too little conservative edge to justify buying NO, and YES is not supported by credible evidence.",
  "timeline_summary": "The newest relevant evidence is a July 1, 2026 social-media post claiming Kardashian said she will run in 2028, but it is not an official announcement or major-news confirmation and is pre-election speculation. A June 30, 2026 odds/prediction-market article is also pre-event and not decisive. No high-quality post-event or official evidence supports a real campaign or plausible path to victory.",
  "source_quality": "weak",
  "confidence_cap_reason": "Mostly aggregator/social/secondary sources; no official or major-news confirmation; far-future speculative election market.",
  "supporting_evidence": [
    {
      "source": "x",
      "title": "kim kardashian says she’ll be running for the 2028 presidential election",
      "url": "https://x.com/ilyremy9/status/2072221702776373499",
      "summary": "A social-media post claims Kardashian said she will run in 2028, but this is unverified and not a reliable basis for a conservative trade."
    },
    {
      "source": "news",
      "title": "Presidential Election Winner 2028 Odds & Prediction Market - CryptoSlate",
      "url": "https://news.google.com/rss/articles/CBMigwFBVV95cUxPZkxlbXBTTHNoQTNEOE9EVTJGTUtMbTEybmxKUldCLTlLQkg1SmFGZndjQXVGUFRGUzV0SzNydDdmSXBQS09XYXYxUjVS...
```

## 46. Will Roberto Sánchez Palomino win the 2026 Peruvian presidential election?

- Top market ID: `947289`
- Condition ID: `0x2cd24d17f5680dc6e7b7d67c712a223ae85550745597e81bd2d2b8d073443951`
- YES/NO price: `0.0005` / `0.9995`
- Duration: `79458 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/a370462a-cafb-4998-bc5c-0df919c7366c.json`

### Market Selection
- Selected ID: `947289`
- Selected condition: `0x2cd24d17f5680dc6e7b7d67c712a223ae85550745597e81bd2d2b8d073443951`
- Selected question: Will Roberto Sánchez Palomino win the 2026 Peruvian presidential election?
- Matches top market: `true`

### Search Plan
- Keywords: `Roberto Sánchez Palomino, 2026 Peruvian presidential election, Peru presidential election 2026, Peru election candidates, Roberto Sánchez campaign`
- Queries:
  - Roberto Sánchez Palomino 2026 Peruvian presidential election
  - Peru presidential election 2026 candidates Roberto Sánchez
  - Will Roberto Sánchez run for president of Peru in 2026
  - Roberto Sánchez Palomino polls 2026 Peru election
  - 2026 Peru presidential election candidates polls

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Roberto Sánchez Palomino 2026 Peruvian presidential election | 10 | 49 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(11) |
| Peru presidential election 2026 candidates Roberto Sánchez | 10 | 44 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(6) |
| Will Roberto Sánchez run for president of Peru in 2026 | 10 | 41 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(1) |
| Roberto Sánchez Palomino polls 2026 Peru election | 10 | 38 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:timed_out(0) |

### Evidence Quality
- Results: `40` total, `40` dated, `26` fresh within 7d, `31` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-04-13T16:17:00+00:00` to `2026-07-02T13:23:28+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=1, market_data_or_odds=3, aggregator=6, social=14, unknown_or_secondary=16`
- Top publishers: `truthsocial.com=16, x.com=15, The Hindu=2, AS/COA=1, DW.com=1, EL PAÍS English=1, StartupHub.ai=1, The Guardian=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The Guardian | wire_or_major | 2026-06-30T00:18:00Z | Peru’s Keiko Fujimori wins presidential election, in latest victory for Latin American right - The Guardian | https://news.google.com/rss/articles/CBMiqAFBVV95cUxOSFRra1l6ZzJZclBXd2V6UzhEazl6RTZxc0xCWUpoMm9WOEFEQTZTelRlQUNNejNQSXpBaEItS1JPZ0Rla0UxNEdyM212Y2tUWEZnckF6UDZZMV9LZjFVa2hkWlAwZ3E3UzJFV3FwRExqckU5SGphd01Ddnc5NHV1WXppSWFEMU5qbFFtN2p6QXpoR1MwYWlhallpTThCVU43VmhrSG1kNzM?oc=5 |
| x | one month later: +$428,930.  A trader who joined Polymarket in June 2026 has already achieved stunning | market_data_or_odds | 2026-06-25T17:09:00Z | Invested $3,692 - one month later: +$428,930.  A trader who joined Polymarket in June 2026 has already achieved stunning | https://x.com/greednvirtue/status/2070192596228493444 |
| news | DW.com | aggregator | 2026-06-30T00:11:30Z | Peru: Fujimori declared winner of presidential election - DW.com | https://news.google.com/rss/articles/CBMikAFBVV95cUxNbDM2cFBmcFphcGM5Y1dfMTMzNWFQdG9vR0picUdVY3kzb250dHZkOXRybFg1c29HdC1acnNuNUlaN21yOWlENmYycjNPSnJJem1xcUhUMi1leUJJOTRJcThGaG5KMXlKTmdiM0dqd0s5RFVLblVxVDFlY2swMVItM3NBMGtoTW82ZlFBRnRxeWvSAZABQVVfeXFMTUJjMXhMY3hETnNKajJhN1hIRmxGbU55UjFabnFNajhSVUZ4cTZ0ZlNwTTc5cFpvUmdRUXNEZUJjX0dmZjlkMHppUFVBTWZ2aXNiTmdDWnFxRHNUS1VvcVJrNjd2aUNuOF9Hb25DOUxTX2oyUlQ2enBzcEN2ZVhpQUNGZ2xVVXEtb3pWOWY3ZjZR?oc=5 |
| news | The Hindu | aggregator | 2026-07-02T08:15:01Z | Roberto Sanchez challenges Fujimori's win in Peru - The Hindu | https://news.google.com/rss/articles/CBMiuAFBVV95cUxNSU0xWFRQTlhGS3hacUNWd21JUkFuTHh4UWJxM1FhLXQwQ0ZVb05ldlF2SmQ5ZVFmYzVPd0E3RjZQYzFVLUdRNlBmZEtPZ3E1TFVOSnQ5UlBMUWc5UV9YYkh2YS1tbmkzM0ZrbmlKX3ZjLXkwQWFQV2ZHYUtiZTgzYU9JamRHQzVVMWs3YnZfcUlpRE1DN2N1T3JqLWVaNlc0S0dvN0dLbTE0cEJJYnoyWlEyY1c1Sklz0gG4AUFVX3lxTE1JTTFYVFBOWEZLeFpxQ1Z3bUlSQW5MeHhRYnEzUWEtdDBDRlVvTmV2UXZKZDllUWZjNU93QTdGNlBjMVUtR1E2UGZkS09ncTVMVU5KdDlSUExRZzlRX1hiSHZhLW1uaTMzRmtuaUpfdmMteTBBYVBXZkdhS2JlODNhT0lqZEdDNVUxazdidl9xSWlETUM3Y3VPcmotZVo2VzRLR283R0ttMTRwQkliejJaUTJjVzVKSXM?oc=5 |
| news | chinadailyhk | aggregator | 2026-06-29T15:21:00Z | Keiko Fujimori takes more than half of votes in Peru presidential election - chinadailyhk | https://news.google.com/rss/articles/CBMiWkFVX3lxTE9BeHBkMGNCZC1zWGdKcml3eEtwdEpKS181eDZFWWQwcTRrcjRMd3ltSktxcmNYc0dhUEE0M0Z1OXJ2b2dveGZ6a2ZfNlVPTTNmQmVId1dfVW5Zdw?oc=5 |
| news | The Hindu | aggregator | 2026-07-02T08:15:01Z | Roberto Sanchez challenges Fujimori's win in Peru - The Hindu | https://news.google.com/rss/articles/CBMisgFBVV95cUxNc0pzWGMxeEhvZDJqeGpNZmVvSzdJOE1nc1J1TFIxNk9jcDF6Q1lnTVBkUGZoZ0E0WFRxTDJuc3JJWmg5UjBGVkh3MVVMSU5acUJOQkhQbzFzckFaUU4xZk1hR0FRZFVxaTRrcGFFdlBuRDhVb3NoMXJRRmpsTXJURkhfOE9DQ0M3RTBneWVraEczNmlaM3p1QlVpdTdqS1lRcHVfZGNCYWF2Qlh0UXU4X1ZB0gG4AUFVX3lxTE1JTTFYVFBOWEZLeFpxQ1Z3bUlSQW5MeHhRYnEzUWEtdDBDRlVvTmV2UXZKZDllUWZjNU93QTdGNlBjMVUtR1E2UGZkS09ncTVMVU5KdDlSUExRZzlRX1hiSHZhLW1uaTMzRmtuaUpfdmMteTBBYVBXZkdhS2JlODNhT0lqZEdDNVUxazdidl9xSWlETUM3Y3VPcmotZVo2VzRLR283R0ttMTRwQkliejJaUTJjVzVKSXM?oc=5 |
| x | x.com | social | 2026-06-27T21:30:00Z | Peru’s Razor-Thin Election and the Strain on Political Democracy A PROUT-informed reading of Peru’s crisis begins not wi | https://x.com/Karmeshvar/status/2070983178698076182 |
| x | x.com | social | 2026-07-01T04:43:00Z | KEIKO FUJIMORI WINS: PERU'S LONG ROAD TO A NEW CONSERVATIVE DAWN  On June 29, 2026, Peru's National Office of Electoral | https://x.com/Carlisitus/status/2072179208290263271 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0010`
- Confidence: `0.8600`
- Edge: `0.0005`
- Reasoning: Post-election evidence strongly indicates Keiko Fujimori, not Roberto Sánchez Palomino, won the 2026 Peruvian presidential election. A legal challenge by Sánchez introduces a tiny residual tail risk, but not enough to make YES attractive on a capital-preservation basis. NO is directionally correct, but the NO price is already 0.9995, leaving essentially no conservative edge and meaningful downside if resolution mechanics or litigation create delay or surprise.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.001,
  "market_probability": 0.0005,
  "edge": 0.0005,
  "confidence": 0.86,
  "reasoning": "Post-election evidence strongly indicates Keiko Fujimori, not Roberto Sánchez Palomino, won the 2026 Peruvian presidential election. A legal challenge by Sánchez introduces a tiny residual tail risk, but not enough to make YES attractive on a capital-preservation basis. NO is directionally correct, but the NO price is already 0.9995, leaving essentially no conservative edge and meaningful downside if resolution mechanics or litigation create delay or surprise.",
  "timeline_summary": "Post-event reports from June 29-30 say Fujimori won or was declared winner; July 2 reports say Roberto Sánchez is challenging the result. The newest evidence is post-event but not decisive in Sánchez's favor; it indicates litigation/challenge after an apparent Fujimori win.",
  "source_quality": "strong",
  "confidence_cap_reason": "none",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Roberto Sanchez challenges Fujimori's win in Peru - The Hindu",
      "url": "https://news.google.com/rss/articles/CBMiuAFBVV95cUxNSU0xWFRQTlhGS3hacUNWd21JUkFuTHh4UWJxM1FhLXQwQ0ZVb05ldlF2SmQ5ZVFmYzVPd0E3RjZQYzFVLUdRNlBmZEtPZ3E1TFVOSnQ5UlBMUWc5UV9YYkh2YS1tbmkzM0ZrbmlKX3ZjLXkwQWFQV2ZHYUtiZTgzYU9JamRHQzVVMWs3YnZfcUlpRE1DN2N1T3JqLWVaNlc0S0dvN0dLbTE0cEJJYnoyWlEyY1c1Sklz0gG4AUFVX3lxTE1JTTFYVFBOWEZLeFpxQ1Z3bUlSQW5MeHhRYnEzUWEtdDBDRlVvTmV2UXZKZDllUWZjNU93QTdGNlBjMVUtR1E2UGZkS09ncTVMVU5KdDlSUExRZzlRX1hiSHZhLW1uaTMzRmtuaUpfdmMteTBBYVBXZkdhS2JlODNhT0lqZEdDNVUxazdidl9xSWlETUM3Y3VPcmotZVo2VzRLR283R0ttMTRwQkliejJaUTJjVzVKSXM?oc=5",
      "summary": "Newest item notes Sánchez is challenging Fujimori's win, creating only a small residual possibility of a different final outcome."
    }
  ],
  "opposing_evidence": [
    {
      "source": "news",
      "title": "Peru’s Keiko Fujimori wins presidential election, in latest victory for Latin American right - The G...
```

## 47. Will Vivek Ramaswamy win the 2028 US Presidential Election?

- Top market ID: `561248`
- Condition ID: `0x64396449b471b10b006285fa49dd9a5df535694de7b4c703fdeb0d88d5c4cd33`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `73647 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/f32f95e2-7ead-42e0-b953-08a22fd302c8.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561248`
- Selected condition: `0x64396449b471b10b006285fa49dd9a5df535694de7b4c703fdeb0d88d5c4cd33`
- Selected question: Will Vivek Ramaswamy win the 2028 US Presidential Election?
- Matches top market: `true`

### Search Plan
- Keywords: `Vivek Ramaswamy, 2028 US Presidential Election, 2028 Republican nominee, US presidential election winner, Vivek Ramaswamy 2028 campaign`
- Queries:
  - Vivek Ramaswamy 2028 US Presidential Election prediction market
  - Will Vivek Ramaswamy win the 2028 US Presidential Election
  - Vivek Ramaswamy 2028 presidential campaign odds
  - 2028 US Presidential Election winner Vivek Ramaswamy market
  - Vivek Ramaswamy 2028 Republican nominee prediction market

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Vivek Ramaswamy 2028 US Presidential Election prediction market | 10 | 39 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:timed_out(0) |
| Will Vivek Ramaswamy win the 2028 US Presidential Election | 10 | 47 | news:ok(15), reddit:ok(5), truth_social:ok(25), x:ok(4) |
| Vivek Ramaswamy 2028 presidential campaign odds | 10 | 36 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:ok(1) |
| 2028 US Presidential Election winner Vivek Ramaswamy market | 10 | 39 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:timed_out(0) |

### Evidence Quality
- Results: `40` total, `40` dated, `32` fresh within 7d, `36` recent within 30d, `1` older than 365d, `0` missing dates
- Time range: `2025-01-27T08:00:00+00:00` to `2026-07-03T01:57:13+00:00`
- Best source tier: `market_data_or_odds`
- Source tiers: `market_data_or_odds=9, aggregator=1, unknown_or_secondary=30`
- Top publishers: `truthsocial.com=30, CryptoSlate=4, DeFi Rate=3, City & State New York=2, NJ.com=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | CryptoSlate | market_data_or_odds | 2026-06-30T23:39:00Z | Presidential Election Winner 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMigwFBVV95cUxPZkxlbXBTTHNoQTNEOE9EVTJGTUtMbTEybmxKUldCLTlLQkg1SmFGZndjQXVGUFRGUzV0SzNydDdmSXBQS09XYXYxUjVSY0JxclBkYkVpTGlLS1N4UEloRlZ4QU1Pd2NLRlFSazl5SlE3MGlZVms3X1hyYUkzalNCX3pLQQ?oc=5 |
| news | CryptoSlate | market_data_or_odds | 2026-06-30T23:39:00Z | Presidential Election Winner 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMigwFBVV95cUxPZkxlbXBTTHNoQTNEOE9EVTJGTUtMbTEybmxKUldCLTlLQkg1SmFGZndjQXVGUFRGUzV0SzNydDdmSXBQS09XYXYxUjVSY0JxclBkYkVpTGlLS1N4UEloRlZ4QU1Pd2NLRlFSazl5SlE3MGlZVms3X1hyYUkzalNCX3pLQQ?oc=5 |
| news | CryptoSlate | market_data_or_odds | 2026-06-30T23:39:00Z | Presidential Election Winner 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMigwFBVV95cUxPZkxlbXBTTHNoQTNEOE9EVTJGTUtMbTEybmxKUldCLTlLQkg1SmFGZndjQXVGUFRGUzV0SzNydDdmSXBQS09XYXYxUjVSY0JxclBkYkVpTGlLS1N4UEloRlZ4QU1Pd2NLRlFSazl5SlE3MGlZVms3X1hyYUkzalNCX3pLQQ?oc=5 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-02T17:48:58Z | Today I am declaring a National Scallops Day to celebrate an action taken by the National Oceanic and Atmospheric Admini... | https://truthsocial.com/@realDonaldTrump/posts/116851640807022172 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-01T23:53:49Z | Just as I promised, Oil Prices are plummeting FAST, and Gas Prices at the pump are dropping too, but not as fast as they... | https://truthsocial.com/@realDonaldTrump/posts/116847413162359390 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-01T16:19:16Z | BIG NEWS! Micron, a truly GREAT American Company, and one of the “HOTTEST” anywhere in the World, has announced a HISTOR... | https://truthsocial.com/@realDonaldTrump/posts/116845625781087003 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-01T10:53:46Z | Village People singer Victor Willis is dead at 74. He was a great and happy guy who loved that I used his groups song, Y... | https://truthsocial.com/@realDonaldTrump/posts/116844345882299067 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-03T01:57:13Z | 250 years ago, on the eve of America’s momentous vote for Independence, Caesar Rodney received word that he was urgently... | https://truthsocial.com/@realDonaldTrump/posts/116853560701003246 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0050`
- Confidence: `0.5500`
- Edge: `-0.0015`
- Reasoning: The 2028 election is still far away and the supplied evidence contains no decisive indication that Vivek Ramaswamy is likely to win the presidency. The market already prices an extremely low probability, and any estimated edge on NO is tiny after fees/spread and far below the required conservative threshold. Most evidence is aggregator odds content or unrelated Trump social posts, so this is not a capital-preservation trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.005,
  "market_probability": 0.0065,
  "edge": 0.0015,
  "confidence": 0.55,
  "reasoning": "The 2028 election is still far away and the supplied evidence contains no decisive indication that Vivek Ramaswamy is likely to win the presidency. The market already prices an extremely low probability, and any estimated edge on NO is tiny after fees/spread and far below the required conservative threshold. Most evidence is aggregator odds content or unrelated Trump social posts, so this is not a capital-preservation trade.",
  "timeline_summary": "Newest relevant item is a 2026-06-30 CryptoSlate prediction-market/odds article about 2028 presidential winner odds, which is pre-event market commentary rather than decisive evidence. The 2028 election has not occurred, and the remaining recent items are largely unrelated Trump posts.",
  "source_quality": "weak",
  "confidence_cap_reason": "Evidence is mostly aggregator/secondary odds pages and unrelated social posts; no high-quality current reporting establishing candidacy strength, nomination path, or election outcome.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Presidential Election Winner 2028 Odds & Prediction Market - CryptoSlate",
      "url": "https://news.google.com/rss/articles/CBMigwFBVV95cUxPZkxlbXBTTHNoQTNEOE9EVTJGTUtMbTEybmxKUldCLTlLQkg1SmFGZndjQXVGUFRGUzV0SzNydDdmSXBQS09XYXYxUjVSY0JxclBkYkVpTGlLS1N4UEloRlZ4QU1Pd2NLRlFSazl5SlE3MGlZVms3X1hyYUkzalNCX3pLQQ?oc=5",
      "summary": "Recent aggregator odds/prediction-market page suggests market-based interest in the 2028 presidential winner field, but it is not decisive evidence for Ramaswamy winning."
    },
    {
      "source": "news",
      "title": "Republican Presidential Nominee 2028 Prediction Market - CryptoSlate",
      "url": "https://news.google.com/rss/articles/CBMihwFBVV95cUxQdUx0eFBhRGhYdWNMbVBQWDlfUnhJbHB3Z0tSY2dmSHlEQU52dWFBRUlTU0dEcnZhMzRwRC1LRm1udUFMQXRfeHdfU19YMXJoN1hNU01SZVB...
```

## 48. Will John Thune win the 2028 Republican presidential nomination?

- Top market ID: `561993`
- Condition ID: `0x7190eccbd0677d5d0ae8cdf598b37e945a346915c666dda11468dc9970657a56`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `50307 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/fbfb0486-059e-4711-9d0c-45b72c484823.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561993`
- Selected condition: `0x7190eccbd0677d5d0ae8cdf598b37e945a346915c666dda11468dc9970657a56`
- Selected question: Will John Thune win the 2028 Republican presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `John Thune, 2028 Republican presidential nomination, 2028 GOP nomination, Republican presidential primary 2028, John Thune 2028`
- Queries:
  - John Thune 2028 Republican presidential nomination
  - John Thune 2028 GOP primary
  - 2028 Republican presidential nomination odds John Thune
  - John Thune presidential run 2028
  - 2028 GOP nomination candidates John Thune

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| John Thune 2028 Republican presidential nomination | 10 | 45 | news:ok(15), reddit:ok(1), truth_social:ok(25), x:ok(5) |
| John Thune 2028 GOP primary | 10 | 56 | news:ok(15), reddit:ok(2), truth_social:ok(25), x:ok(20) |
| 2028 Republican presidential nomination odds John Thune | 10 | 45 | news:ok(18), reddit:ok(0), truth_social:ok(25), x:ok(3) |
| John Thune presidential run 2028 | 10 | 53 | news:ok(15), reddit:ok(8), truth_social:ok(25), x:ok(13) |

### Evidence Quality
- Results: `40` total, `40` dated, `29` fresh within 7d, `35` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2025-11-20T18:54:00+00:00` to `2026-07-01T16:56:26+00:00`
- Best source tier: `market_data_or_odds`
- Source tiers: `market_data_or_odds=3, aggregator=1, social=11, unknown_or_secondary=25`
- Top publishers: `truthsocial.com=25, x.com=14, Washington Examiner=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | Washington Examiner | aggregator | 2026-06-26T05:10:00Z | Bob Cusack on John Thune to be ousted 2028 primaries? - Washington Examiner | https://news.google.com/rss/articles/CBMiXEFVX3lxTE04RDItODlfRFFuczFXOTBsTzZtbHJYenFRU3VXd3hoMGI5RDRUd1JTUy1DRWxMU0t5UzdVNXZOX2duRjRLZDdYSXZRMGV1NC1Da3hLVzdTVjg2My1h?oc=5 |
| x | x.com | social | 2026-06-27T01:47:00Z | Republicans have control, but the rinos keep everything from moving forward. John Cornyn already lost his primary and Jo | https://x.com/TeeRat821450/status/2070685459647197561 |
| x | x.com | social | 2026-06-26T16:23:00Z | Turns out I was right about John Thune being a traitor to the American people. Hopefully the South Dakota GOP has a prim | https://x.com/jimmy_jam72/status/2070543359114911798 |
| x | x.com | social | 2026-06-27T16:45:00Z | What we had confirmed this past couple of days is @LeaderJohnThune with backing from the @SDGOP does not desire voter ID | https://x.com/sadantnan/status/2070911485170311515 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-01T16:56:26Z | How the Republican Senate is not firing the Parliamentarian, who was appointed by Radical Left Senator Harry Reid, and B... | https://truthsocial.com/@realDonaldTrump/posts/116845771905594037 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-01T16:56:26Z | How the Republican Senate is not firing the Parliamentarian, who was appointed by Radical Left Senator Harry Reid, and B... | https://truthsocial.com/@realDonaldTrump/posts/116845771905594037 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-01T16:56:26Z | How the Republican Senate is not firing the Parliamentarian, who was appointed by Radical Left Senator Harry Reid, and B... | https://truthsocial.com/@realDonaldTrump/posts/116845771905594037 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T01:24:14Z | I am pleased to announce the nomination of Judge John Cronan to the United States Sentencing Commission. Judge Cronan is... | https://truthsocial.com/@realDonaldTrump/posts/116836444022478348 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0030`
- Confidence: `0.5600`
- Edge: `-0.0035`
- Reasoning: John Thune remains an extremely unlikely 2028 Republican presidential nominee based on the available evidence. The cited material concerns his Senate leadership and possible 2028 South Dakota Senate primary vulnerability, not a presidential campaign, donor operation, polling strength, endorsements for president, or nomination-path evidence. The market price is already very low, and the estimated downside edge versus NO is far too small for a conservative trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.003,
  "market_probability": 0.0065,
  "edge": -0.0035,
  "confidence": 0.56,
  "reasoning": "John Thune remains an extremely unlikely 2028 Republican presidential nominee based on the available evidence. The cited material concerns his Senate leadership and possible 2028 South Dakota Senate primary vulnerability, not a presidential campaign, donor operation, polling strength, endorsements for president, or nomination-path evidence. The market price is already very low, and the estimated downside edge versus NO is far too small for a conservative trade.",
  "timeline_summary": "Newest relevant evidence is pre-event and indirect: Trump criticized Thune on July 1, 2026 over the Senate parliamentarian, while praising him on June 25 over an Iran vote. Recent social posts discuss possible Senate primary challenges in 2028, not the Republican presidential nomination. No decisive post-event or campaign-launch evidence exists.",
  "source_quality": "weak",
  "confidence_cap_reason": "Evidence is mostly social/secondary and indirect; no high-quality source addresses Thune running for or gaining traction in the 2028 presidential nomination.",
  "supporting_evidence": [
    {
      "source": "truth_social",
      "title": "Trump thanks Leader John Thune after Iran vote",
      "url": "https://truthsocial.com/@realDonaldTrump/posts/116808568420301784",
      "summary": "Trump publicly thanked Thune for Senate action, showing Thune remains a visible national Republican leader, but this is not evidence of a presidential nomination campaign."
    }
  ],
  "opposing_evidence": [
    {
      "source": "truth_social",
      "title": "Trump calls on Thune to fire the Parliamentarian",
      "url": "https://truthsocial.com/@realDonaldTrump/posts/116845771905594037",
      "summary": "Trump publicly pressured Thune, suggesting tension with the dominant party figure whose support would likely matter in a 2028 GOP presidential contest."
    },
...
```

## 49. Will Gina Raimondo win the 2028 Democratic presidential nomination?

- Top market ID: `559670`
- Condition ID: `0xcb239105ed21a2420ba4d85090b9bc32755c56601ffdc528afd17fd6282fe930`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `108078 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/d7320e0d-da7a-4925-aac2-9c041b319160.json`

### Market Selection
- Selected ID: `559670`
- Selected condition: `0xcb239105ed21a2420ba4d85090b9bc32755c56601ffdc528afd17fd6282fe930`
- Selected question: Will Gina Raimondo win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Gina Raimondo, 2028 Democratic presidential nomination, 2028 Democratic primary, Democratic Party nominee 2028, US presidential election 2028`
- Queries:
  - Gina Raimondo 2028 Democratic presidential nomination
  - Gina Raimondo 2028 Democratic primary
  - 2028 Democratic presidential nominee Gina Raimondo
  - Gina Raimondo presidential campaign 2028
  - 2028 Democratic Party presidential nomination candidates

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Gina Raimondo 2028 Democratic presidential nomination | 10 | 39 | news:ok(15), reddit:ok(1), truth_social:ok(25), x:timed_out(0) |
| Gina Raimondo 2028 Democratic primary | 10 | 42 | news:ok(15), reddit:ok(5), truth_social:ok(25), x:timed_out(0) |
| 2028 Democratic presidential nominee Gina Raimondo | 10 | 39 | news:ok(15), reddit:ok(4), truth_social:ok(25), x:timed_out(0) |
| Gina Raimondo presidential campaign 2028 | 10 | 45 | news:ok(19), reddit:ok(6), truth_social:ok(25), x:timed_out(0) |

### Evidence Quality
- Results: `40` total, `40` dated, `19` fresh within 7d, `32` recent within 30d, `1` older than 365d, `0` missing dates
- Time range: `2025-04-30T07:00:00+00:00` to `2026-07-01T23:53:49+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=5, aggregator=15, unknown_or_secondary=20`
- Top publishers: `truthsocial.com=20, The Boston Globe=5, Politico=4, WJAR=4, Quiver Quantitative=2, Time Magazine=2, Rhode Island Current=1, The Guardian=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-29T18:40:01Z | Today’s Historic Slaughter Decision by the Supreme Court is the Greatest Increase in Presidential Power in the last 100 ... | https://truthsocial.com/@realDonaldTrump/posts/116834854601794123 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-29T15:24:48Z | To show the importance of the Slaughter Case, 90 years of precedent has been COMPLETELY AND UNEQUIVOCALLY OVERRULED, gre... | https://truthsocial.com/@realDonaldTrump/posts/116834086981971752 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-29T14:51:10Z | BIG WIN just moments ago at the Supreme Court, in the Slaughter Case, confirming Presidential Power in our Country to re... | https://truthsocial.com/@realDonaldTrump/posts/116833954690924756 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T01:26:01Z | I am pleased to announce the nomination of Jason Manion to the United States Sentencing Commission. Jason is General Cou... | https://truthsocial.com/@realDonaldTrump/posts/116836451044750555 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T01:24:14Z | I am pleased to announce the nomination of Judge John Cronan to the United States Sentencing Commission. Judge Cronan is... | https://truthsocial.com/@realDonaldTrump/posts/116836444022478348 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T01:23:35Z | I am pleased to announce the nomination of Justice Gregory Cook to serve as a Judge on the U.S. District Court for the N... | https://truthsocial.com/@realDonaldTrump/posts/116836441513735171 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T01:22:43Z | I am pleased to announce the nomination of Anna St. John to serve as a Judge on the U.S. Court of Appeals for the Fifth ... | https://truthsocial.com/@realDonaldTrump/posts/116836438077978555 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-29T18:40:01Z | Today’s Historic Slaughter Decision by the Supreme Court is the Greatest Increase in Presidential Power in the last 100 ... | https://truthsocial.com/@realDonaldTrump/posts/116834854601794123 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0050`
- Confidence: `0.7800`
- Edge: `-0.0025`
- Reasoning: Recent credible reporting says Gina Raimondo has backed away from or ruled out a 2028 presidential run, which makes a YES resolution very unlikely. However, the market is already pricing YES below 1%, so there is no conservative tradable edge: buying NO at 0.9925 offers only about 0.25 percentage points of estimated value, far below the required threshold and with poor capital efficiency.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.005,
  "market_probability": 0.0075,
  "edge": -0.0025,
  "confidence": 0.78,
  "reasoning": "Recent credible reporting says Gina Raimondo has backed away from or ruled out a 2028 presidential run, which makes a YES resolution very unlikely. However, the market is already pricing YES below 1%, so there is no conservative tradable edge: buying NO at 0.9925 offers only about 0.25 percentage points of estimated value, far below the required threshold and with poor capital efficiency.",
  "timeline_summary": "Newest decisive evidence is from 2026-06-09, pre-nomination but post-statement reporting that Raimondo will not seek the presidency in 2028. This supersedes older speculative contender lists and market-odds articles.",
  "source_quality": "strong",
  "confidence_cap_reason": "Future political decisions can change, and evidence is based on reporting/headlines rather than an official campaign filing or direct full transcript.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Raimondo backs away from 2028 presidential run - Politico",
      "url": "https://news.google.com/rss/articles/CBMihwFBVV95cUxPRXNuaE9LS3NZTTYwbVNuYlc3WXEwd1NhdzZiMEFzRW9vWENXSF8tbk84QzI4UnJ0TmpIVUh0cFF6TE9adTFNdDRzVE5TQVlrN2pNQm5SaDV4N2t0enhwb1RLbllhbkR1V3BNNlNyVVpCM05QaHd4OVlIMnBNd1g5Zlp6ejRNMFk?oc=5",
      "summary": "Major political outlet reports Raimondo is backing away from a 2028 presidential run."
    },
    {
      "source": "news",
      "title": "‘Politics is in a crazy place right now’: Gina Raimondo won’t run for president in 2028 - The Boston Globe",
      "url": "https://news.google.com/rss/articles/CBMiigFBVV95cUxQMmFTcE1LSXdOQTRuTUFGWU55NDh0TTRWeEZTSS1zSXpaTWk1WFpqNmQxTGtXZl9iOGZvTl9hOXl3dVk3UFNtZUU2QkpGRld6V1k0MHdPbnNSR0hXd3JJWlVvWTB1NUJ6N2xqakQwTnVOaWw0WU90cUx0a0VqUmVkdHFoRnpzZG8yaVE?oc=5",
      "summary": "Regional major outlet headline says Raimondo will not run for president in 2028."
    },
    {
     ...
```

## 50. Will Jasmine Crockett win the 2028 Democratic presidential nomination?

- Top market ID: `559692`
- Condition ID: `0x3cd6e52603d80ddbbdac9b1a4d43f9b7faa6aae4fae4d0fdfad3bd58454da7d3`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `84240 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit-2026-07-03-top50/audit/1d386912-60fe-426d-9745-18670878f9b5.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559692`
- Selected condition: `0x3cd6e52603d80ddbbdac9b1a4d43f9b7faa6aae4fae4d0fdfad3bd58454da7d3`
- Selected question: Will Jasmine Crockett win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Jasmine Crockett, 2028 Democratic presidential nomination, 2028 Democratic primaries, Democratic nominee 2028, US presidential election 2028`
- Queries:
  - Jasmine Crockett 2028 Democratic presidential nomination
  - Will Jasmine Crockett run for president in 2028
  - 2028 Democratic presidential primary candidates Jasmine Crockett
  - Democratic nominee 2028 prediction market Jasmine Crockett
  - Jasmine Crockett presidential campaign 2028

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Jasmine Crockett 2028 Democratic presidential nomination | 10 | 55 | news:ok(15), reddit:ok(13), truth_social:ok(25), x:ok(16) |
| Will Jasmine Crockett run for president in 2028 | 10 | 63 | news:ok(15), reddit:ok(20), truth_social:ok(25), x:ok(20) |
| 2028 Democratic presidential primary candidates Jasmine Crockett | 10 | 38 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:timed_out(0) |
| Democratic nominee 2028 prediction market Jasmine Crockett | 10 | 35 | news:ok(15), reddit:ok(0), truth_social:ok(25), x:timed_out(0) |

### Evidence Quality
- Results: `40` total, `40` dated, `16` fresh within 7d, `18` recent within 30d, `8` older than 365d, `0` missing dates
- Time range: `2025-02-20T16:40:00+00:00` to `2026-07-02T17:35:06+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=4, market_data_or_odds=2, aggregator=5, social=15, unknown_or_secondary=14`
- Top publishers: `truthsocial.com=15, x.com=15, Silver Bulletin=2, The New York Times=2, CryptoSlate=1, DeFi Rate=1, NBC Los Angeles=1, New York Magazine=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-07-02T17:35:06Z | Texas U.S. Senate Election 2026: Latest Polls - The New York Times | https://news.google.com/rss/articles/CBMiigFBVV95cUxNRnFTY28wbS10QjZaN2NoLURKTUNYNkRlVXJFenVsTWphQVBQS2lySHdTOVVKTGhSSVRsX2JSeVEwUE9hMWpVdWU5Z2JESHJSalV5ZFEtQm5sTzY3LWQ5NFR3WjhLeE9IaUQ4VDRoZkhUOHRxQkc1cnR1TG5YVThJLVlJeW10QkxBYVE?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-02T17:35:06Z | Texas U.S. Senate Election 2026: Latest Polls - The New York Times | https://news.google.com/rss/articles/CBMiigFBVV95cUxNRnFTY28wbS10QjZaN2NoLURKTUNYNkRlVXJFenVsTWphQVBQS2lySHdTOVVKTGhSSVRsX2JSeVEwUE9hMWpVdWU5Z2JESHJSalV5ZFEtQm5sTzY3LWQ5NFR3WjhLeE9IaUQ4VDRoZkhUOHRxQkc1cnR1TG5YVThJLVlJeW10QkxBYVE?oc=5 |
| news | CryptoSlate | market_data_or_odds | 2026-06-27T05:39:00Z | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T21:09:31Z | I just spoke with Senator Roger Marshall, and informed him that the Great State of Kansas has been approved to be given ... | https://truthsocial.com/@realDonaldTrump/posts/116841104752414661 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-02T13:23:28Z | How about this? Micron, a GREAT American Company, announced that they are putting in 250 Million Dollars into the Trump ... | https://truthsocial.com/@realDonaldTrump/posts/116850596821921968 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-07-01T16:19:16Z | BIG NEWS! Micron, a truly GREAT American Company, and one of the “HOTTEST” anywhere in the World, has announced a HISTOR... | https://truthsocial.com/@realDonaldTrump/posts/116845625781087003 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T23:34:29Z | I just spoke with Governor Brian Kemp, and informed him that the Great State of Georgia has been approved to be given $3... | https://truthsocial.com/@realDonaldTrump/posts/116841674801545467 |
| truth_social | truthsocial.com | unknown_or_secondary | 2026-06-30T23:11:26Z | Congratulations to Rachel Campos-Duffy on her new book, “All American Patriotism: Celebrating 250 Years of America’s Gre... | https://truthsocial.com/@realDonaldTrump/posts/116841584133441515 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0080`
- Confidence: `0.5500`
- Edge: `0.0015`
- Reasoning: Jasmine Crockett remains a plausible but very long-shot 2028 Democratic nominee. The available evidence does not show a decisive campaign launch, national polling strength, major endorsements, fundraising dominance, or a clear path to the nomination. Some attention around Texas politics may raise her visibility, but the market price is already in long-shot territory and the estimated edge is far too small for a capital-preservation trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.008,
  "market_probability": 0.0065,
  "edge": 0.0015,
  "confidence": 0.55,
  "reasoning": "Jasmine Crockett remains a plausible but very long-shot 2028 Democratic nominee. The available evidence does not show a decisive campaign launch, national polling strength, major endorsements, fundraising dominance, or a clear path to the nomination. Some attention around Texas politics may raise her visibility, but the market price is already in long-shot territory and the estimated edge is far too small for a capital-preservation trade.",
  "timeline_summary": "Newest relevant evidence is pre-event and indirect: a July 2026 NYT item concerns Texas Senate polling, not the 2028 Democratic nomination. Recent odds/prediction-market articles are secondary and not decisive. The nomination event is still well in the future, with no current high-quality post-event evidence establishing Crockett as a leading contender.",
  "source_quality": "weak",
  "confidence_cap_reason": "Evidence is mostly indirect, stale, aggregator/odds-based, or unrelated social content; no decisive high-quality source on the nomination race.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Texas U.S. Senate Election 2026: Latest Polls - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMiigFBVV95cUxNRnFTY28wbS10QjZaN2NoLURKTUNYNkRlVXJFenVsTWphQVBQS2lySHdTOVVKTGhSSVRsX2JSeVEwUE9hMWpVdWU5Z2JESHJSalV5ZFEtQm5sTzY3LWQ5NFR3WjhLeE9IaUQ4VDRoZkhUOHRxQkc1cnR1TG5YVThJLVlJeW10QkxBYVE?oc=5",
      "summary": "Recent major-source item indicates Crockett is relevant in Texas statewide politics, which could modestly increase national visibility, but it is not direct evidence about the 2028 nomination."
    },
    {
      "source": "news",
      "title": "James Talarico vs. Jasmine Crockett Chances of Beating Texas Republicans - Newsweek",
      "url": "https://news.google.com/rss/articles/CBMijwFBVV95cUxQOUdNajh2alY2NnYwdGhXVktO...
```

