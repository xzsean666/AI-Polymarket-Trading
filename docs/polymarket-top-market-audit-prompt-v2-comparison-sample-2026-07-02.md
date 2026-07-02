# Polymarket Top Market Audit

- Generated at: 2026-07-02 09:36:38.800165906 UTC
- Config: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../configs/production.example.toml`
- LLM: `openai` / `gpt-5.5`
- Search sources: `news, reddit`
- Limit: `100`
- Top market fetch limit: `100`
- Concurrency: `2`
- Per-market timeout seconds: `360`
- Problem markets: `2`

## Summary

| # | Top Market | YES | NO | Match | AI P(YES) | Gap | Action | Conf | Risk | Evidence | Fresh 7d | Best Source | Flags |
|---:|---|---:|---:|---|---:|---:|---|---:|---|---:|---:|---|---|
| 1 | Will USA win the 2026 FIFA World Cup? | 0.0275 | 0.9725 | yes | 0.0350 | 0.0075 | NoTrade | 0.56 | decision_not_executable | 5 | 40 | wire_or_major | low_confidence |
| 2 | Will Mexico win the 2026 FIFA World Cup? | 0.0355 | 0.9645 | yes | 0.0400 | 0.0045 | NoTrade | 0.62 | decision_not_executable | 5 | 40 | wire_or_major |  |
| 6 | Will Belgium win the 2026 FIFA World Cup? | 0.0155 | 0.9845 | yes | 0.0180 | 0.0025 | NoTrade | 0.62 | decision_not_executable | 5 | 39 | wire_or_major |  |
| 8 | Will Paraguay win the 2026 FIFA World Cup? | 0.0015 | 0.9985 | yes | 0.0060 | 0.0045 | NoTrade | 0.70 | decision_not_executable | 5 | 40 | wire_or_major |  |
| 13 | Will France win the 2026 FIFA World Cup? | 0.3505 | 0.6495 | yes | 0.3400 | -0.0105 | NoTrade | 0.62 | decision_not_executable | 5 | 40 | wire_or_major |  |
| 14 | Will Algeria win the 2026 FIFA World Cup? | 0.0005 | 0.9995 | yes | 0.0030 | 0.0025 | NoTrade | 0.68 | decision_not_executable | 5 | 40 | wire_or_major |  |
| 19 | Will Austria win the 2026 FIFA World Cup? | 0.0015 | 0.9985 | yes | 0.0012 | -0.0003 | NoTrade | 0.68 | decision_not_executable | 5 | 40 | wire_or_major |  |
| 23 | Will Jesus Christ return before 2027? | 0.0185 | 0.9815 | yes | 0.0001 | -0.0184 | NoTrade | 0.60 | decision_not_executable | 5 | 0 | wire_or_major | no_fresh_evidence |
| 24 | Will Oprah Winfrey win the 2028 Democratic presidential nomination? | 0.0075 | 0.9925 | yes | 0.0020 | -0.0055 | NoTrade | 0.55 | decision_not_executable | 5 | 2 | wire_or_major | low_confidence |
| 40 | Strait of Hormuz traffic returns to normal by end of June? | 0.0025 | 0.9975 | yes | 0.0100 | 0.0075 | NoTrade | 0.80 | decision_not_executable | 5 | 26 | wire_or_major |  |
| 52 | Will the US confirm that aliens exist before 2027? | 0.0650 | 0.9350 | yes | 0.0450 | -0.0200 | NoTrade | 0.58 | decision_not_executable | 5 | 7 | official | low_confidence |
| 55 | Will Trump acquire Greenland before 2027? | 0.0535 | 0.9465 | yes | 0.0250 | -0.0285 | NoTrade | 0.72 | decision_not_executable | 5 | 2 | wire_or_major |  |
| 77 | Will Elon Musk win the 2028 US Presidential Election? | 0.0075 | 0.9925 | yes | 0.0010 | -0.0065 | NoTrade | 0.60 | decision_not_executable | 5 | 0 | wire_or_major | no_fresh_evidence |
| 91 | Will Andy Beshear win the 2028 US Presidential Election? | 0.0105 | 0.9895 | yes | 0.0350 | 0.0245 | NoTrade | 0.58 | decision_not_executable | 5 | 2 | wire_or_major | low_confidence |

## 1. Will USA win the 2026 FIFA World Cup?

- Top market ID: `558943`
- Condition ID: `0xcdb1f0400949238a63d3e88243d2ada08cd9c2a71985ced9f0cfd5e66354cf90`
- YES/NO price: `0.0275` / `0.9725`
- Duration: `96400 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/2caf40c3-e7a1-4a38-b687-db61afbf386e.json`
- Flags: `low_confidence`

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
  - Will USA win the 2026 World Cup betting odds
  - USMNT 2026 World Cup outright winner

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| USA win 2026 FIFA World Cup prediction market | 10 | 16 | news:ok(15), reddit:ok(1) |
| United States 2026 FIFA World Cup winner odds | 10 | 18 | news:ok(15), reddit:ok(3) |
| 2026 FIFA World Cup winner market USA | 10 | 23 | news:ok(26), reddit:ok(4) |
| Will USA win the 2026 World Cup betting odds | 10 | 17 | news:ok(15), reddit:ok(2) |

### Evidence Quality
- Results: `40` total, `40` dated, `40` fresh within 7d, `40` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-06-28T11:00:00+00:00` to `2026-07-02T07:14:03+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=2, subject_specialist=1, market_data_or_odds=28, aggregator=9`
- Top publishers: `FOX Sports=10, USA Today=7, Goal.com=4, Yahoo Sports=4, CBS Sports=3, Squawka=3, AL.com=2, The New York Times=2`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-07-02T04:38:00Z | United States vs. Belgium 2026 World Cup odds: Americans in a toss-up to make quarterfinals - The New York Times | https://news.google.com/rss/articles/CBMikwFBVV95cUxPQkoyVnFtRzhFRXh5Y19SR1JQbTd0d2ZOM3BDYm9iQjBKbng5eVIzdzFCN3g5UGZrdExIdXhHckY5aUhFR3pHdWRfMThIVThfX2hGNnNzaWV4U2lqQy1BMk1BTHozYklNNS1sSnlDdi1zd05ReXVCaGx3OXpqZjJaamZnMmZvQnlYWWdQckJQNGFVR1E?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-02T04:38:00Z | United States vs. Belgium 2026 World Cup odds: Americans in a toss-up to make quarterfinals - The New York Times | https://news.google.com/rss/articles/CBMikwFBVV95cUxPQkoyVnFtRzhFRXh5Y19SR1JQbTd0d2ZOM3BDYm9iQjBKbng5eVIzdzFCN3g5UGZrdExIdXhHckY5aUhFR3pHdWRfMThIVThfX2hGNnNzaWV4U2lqQy1BMk1BTHozYklNNS1sSnlDdi1zd05ReXVCaGx3OXpqZjJaamZnMmZvQnlYWWdQckJQNGFVR1E?oc=5 |
| news | ESPN | subject_specialist | 2026-07-02T04:34:00Z | USMNT World Cup bracket scenarios, odds to advance, predicted path to knockouts - ESPN | https://news.google.com/rss/articles/CBMi2wFBVV95cUxPMFJWcEszMl9kNHQ0YVNDOTQ1RFRuRVJvdW9jT21DakVoQ21vWjZkVTc5eUE2Vi11ZHUwNEVwajVwYzVMRDFaWHNfZzNLb3dlQjRGRzFST0VnNk9VYk45RVVjQTdKZVZkRnlIaUJLd1QzbHhTUktkVEluclAwaEk5N3lzV0d5Y0VYYnJGclUwUFpsOXp4Mmg1NTBMbVc1MTJUaF95ZUk4SXY5aGlfNHJzY3lxUFR1SzlMSnRSUE5VdHMtSGhXUEUwZlBKZXRnQldQX0JEcUlsNEdwQ0k?oc=5 |
| news | Yahoo Sports | market_data_or_odds | 2026-07-02T03:40:00Z | 2026 World Cup betting: Odds for every knockout stage team to win it all - Yahoo Sports | https://news.google.com/rss/articles/CBMizwFBVV95cUxPZl9mR3RjMlRHVi1lOTltdWtfbkthQWdBdVZUOGhrYWdWNHVDbGdjOXhzQ2tqaFhsb1llTUJCYU43V2J2NWstSTBqV0U5bldtWUhpZFVmT3R0MHRhUVRQdmlWSGVVcDNqV1pHaGhUVkI2M1FId0hoRkVjMzc1ZkpidW51UnJmVVBRa1ZNYkloY3psaUdMVXMyeXM0NmhqVzluckFKcl8taHVmNEwxeWZNTkg5d0lySlBuNVRPU192dmR0ZDJLNVkyUGhkUGx6anc?oc=5 |
| news | USA Today | market_data_or_odds | 2026-07-02T03:26:00Z | USMNT odds to win the World Cup take major jump after win over Bosnia - USA Today | https://news.google.com/rss/articles/CBMivgFBVV95cUxNYUZfZEE2aDJUWHpEelZRNDZQalpRTzFNUXJEeWdsVDE5T3ZlSDJwVF93MUFFUmIyNUdVX3g3eXktUDNfWWpTZjJhZVVYSVE4MWlTQW9Wa0haeWhzVUhscUk5aDloNWNfeUpmWS1HZ1czdlhUY3FVRlcyeXRfdERVQjFrTmJmXzBnWmp4MjJYajhURTFsWUVNaTBDbFJFdFpoTTBUS2FKWnJzSzNqS1pOMFdHRzM4WnZWaHBZaGN3?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0350`
- Confidence: `0.5600`
- Edge: `0.0075`
- Reasoning: USA appears to be alive in the knockout stage and may be roughly a toss-up or slight favorite against Belgium, which supports a non-trivial but still low title probability. However, winning the World Cup still requires multiple additional wins against likely elite opponents. The market price of 2.75% is close to a reasonable estimate around 3%–4%, and the edge is far below the conservative trading threshold. Sources are largely odds/previews rather than decisive post-event evidence.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.035,
  "market_probability": 0.0275,
  "edge": 0.0075,
  "confidence": 0.56,
  "reasoning": "USA appears to be alive in the knockout stage and may be roughly a toss-up or slight favorite against Belgium, which supports a non-trivial but still low title probability. However, winning the World Cup still requires multiple additional wins against likely elite opponents. The market price of 2.75% is close to a reasonable estimate around 3%–4%, and the edge is far below the conservative trading threshold. Sources are largely odds/previews rather than decisive post-event evidence.",
  "timeline_summary": "Newest evidence from July 2 is pre-match odds/preview coverage for USA vs Belgium in the Round of 16, indicating USA is alive and roughly a toss-up/slight favorite to make the quarterfinals. There is no post-event evidence that USA has advanced further or won the tournament.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Mostly odds/previews and aggregator betting coverage; no official or decisive tournament-resolution evidence.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "United States vs. Belgium 2026 World Cup odds: Americans in a toss-up to make quarterfinals - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMikwFBVV95cUxPQkoyVnFtRzhFRXh5Y19SR1JQbTd0d2ZOM3BDYm9iQjBKbng5eVIzdzFCN3g5UGZrdExIdXhHckY5aUhFR3pHdWRfMThIVThfX2hGNnNzaWV4U2lqQy1BMk1BTHozYklNNS1sSnlDdi1zd05ReXVCaGx3OXpqZjJaamZnMmZvQnlYWWdQckJQNGFVR1E?oc=5",
      "summary": "Major-source odds coverage suggests USA is in the Round of 16 and roughly a toss-up against Belgium to reach the quarterfinals."
    },
    {
      "source": "news",
      "title": "USMNT World Cup bracket scenarios, odds to advance, predicted path to knockouts - ESPN",
      "url": "https://news.google.com/rss/articles/CBMi2wFBVV95cUxPMFJWcEszMl9kNHQ0YVNDOTQ1RFRuRVJvdW9jT21DakVoQ21vWjZkVTc5eUE2Vi11ZHUwNEVwajVwYzVMRDFaWHNfZzNLb3dl...
```

## 2. Will Mexico win the 2026 FIFA World Cup?

- Top market ID: `558945`
- Condition ID: `0x5ccfe1b69a582d2985db08a8481a0d74c314b1fce9b4711ae2efb2c6467fe6aa`
- YES/NO price: `0.0355` / `0.9645`
- Duration: `86812 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/1d93f824-bcef-4c27-9bc5-2fb15714170c.json`

### Market Selection
- Selected ID: `558945`
- Selected condition: `0x5ccfe1b69a582d2985db08a8481a0d74c314b1fce9b4711ae2efb2c6467fe6aa`
- Selected question: Will Mexico win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Mexico, 2026 FIFA World Cup, FIFA World Cup winner, Mexico national football team, World Cup 2026`
- Queries:
  - Mexico win 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup winner Mexico odds
  - Mexico national team 2026 World Cup chances
  - Will Mexico win the 2026 FIFA World Cup market
  - 2026 World Cup outright winner Mexico

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Mexico win 2026 FIFA World Cup prediction market | 10 | 16 | news:ok(15), reddit:ok(1) |
| 2026 FIFA World Cup winner Mexico odds | 10 | 19 | news:ok(15), reddit:ok(4) |
| Mexico national team 2026 World Cup chances | 10 | 28 | news:ok(16), reddit:ok(12) |
| Will Mexico win the 2026 FIFA World Cup market | 10 | 25 | news:ok(15), reddit:ok(10) |

### Evidence Quality
- Results: `40` total, `40` dated, `40` fresh within 7d, `40` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-06-29T01:17:00+00:00` to `2026-07-02T07:11:01+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=4, subject_specialist=1, market_data_or_odds=23, aggregator=12`
- Top publishers: `FOX Sports=8, CBS Sports=3, Squawka=3, The New York Times=3, USA Today=3, Complex=2, Crypto Briefing=2, DraftKings Network=2`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-07-01T22:54:12Z | 2026 FIFA Men's World Cup: How Mexico made the Round of 32 - The Athletic - The New York Times | https://news.google.com/rss/articles/CBMitwFBVV95cUxQbmZ6bUdRUXBFOHRGcHlSMWZhLXZqVFRNeWxMSDJEX2pXMDd3NURxU2Nxa2Zmd2IwYjVZYl9qQk5NalozY092Z0R3MnI0S3NVZ3QxLVYwRXN6bTk2Mi1YaWNDWURhNnEtU2ZRc2Y1Wmh5OVA3aGNEcm94VzBXWlRZTmF6SUItOWZXYXYtSlhoNUJGNWR2bDlfWDFyWWNSeFhBdnZIMnBYYXRXaXItemFTY2t0b3hpcm8?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-02T04:01:24Z | 2026 World Cup forecast: Latest odds and updates - The Athletic - The New York Times | https://news.google.com/rss/articles/CBMitgFBVV95cUxOdHJ0aEVaZkV1cm96c1RHYnJ2cml5M2FtLUpBNEdnR3ZsSGxuYW5Lay1PYlBkMERlS19tN0UzdDZ2bTl3a0tOTF9lRm5CeXdBcnlJNU56alZOT0l6cmU3UjkzcDY0UEhKbXNEWVEzMzMyWVYyUmUtZVZJbHFTMG5TbllVRE8tV0w1enNSaUZfSjN5STlNN3lJOGN2MmItX0VPYlYxem9nX3Y0OU5LY1lIWXQ3LUgydw?oc=5 |
| news | BBC | wire_or_major | 2026-07-01T05:38:14Z | World Cup 2026: Mexico rampant at Azteca - could England be next in last 16? - BBC | https://news.google.com/rss/articles/CBMiZ0FVX3lxTE8wWHBYS1VzT0pDeW5OZjc5RnFUazZiZzRneVVHRklZTzJOeTRrZzhDcXJHRHU3bE5YekhmRHljTWM5Sk5VdmxIb3BjeTZIZ1lFWk4zQUtsbTJnZ0VfRmFJOENYNWt1THM?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-02T07:11:01Z | Mexico into the top six: Re-ranking the 48 World Cup teams after day 20 - The Athletic - The New York Times | https://news.google.com/rss/articles/CBMihwFBVV95cUxPdEVvWWlYZURjWm91RmNiUkpZUUtPWnV2aXhQMENGQzhaOGFIcDFzbmNfaWRINWNMd2oyTGhKSTJfWVFhT2NwdkVfZWVwVUN4NHVZSC1Gb3JIQy1XWFZFaDd4T3RkRm4ycGgwbnZ2aDU5cHdUdFBQU3lJWEMwd2VvZ0tUVkhtQ00?oc=5 |
| news | ESPN | subject_specialist | 2026-07-02T04:42:00Z | 2026 FIFA World Cup match schedule: Fixtures, results, features - ESPN | https://news.google.com/rss/articles/CBMi0AFBVV95cUxNazBRZDFsYjkyM1lXUGRBZzU2c3FfaHdOTWNtTUZGMWZhR1FCdDd1LTJ5U0VBN1FHbFZWRndrMzZVUTNGUFZqa3A5U3pLT1lreXNMZllmU2pPQUFFOGhCTEJoZHlnWFM3VU1xM0ZxNWJiZG4zMTA5OTZqQUlzUGp3Zm1tSXpWeGViTEFvdUVaaTgtcVdUTnZqX2F3eFdKWnNsTHBFRUl3OVVxTF91TE5udTZlNVF5UTFoU2hpdjJjSDdKZE5JNV9XNENMS290NWtu?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0400`
- Confidence: `0.6200`
- Edge: `0.0055`
- Reasoning: Mexico appears to have advanced into the knockout stage and is receiving positive coverage after strong performances, but the market price already broadly reflects a small but live title chance. Mexico still faces a difficult path, including being listed as an underdog against England in the next knockout match. The estimated edge versus the YES price is too small for a capital-preservation trade, and there is no basis to buy NO because the NO price is also close to fair.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.04,
  "market_probability": 0.0345,
  "edge": 0.0055,
  "confidence": 0.62,
  "reasoning": "Mexico appears to have advanced into the knockout stage and is receiving positive coverage after strong performances, but the market price already broadly reflects a small but live title chance. Mexico still faces a difficult path, including being listed as an underdog against England in the next knockout match. The estimated edge versus the YES price is too small for a capital-preservation trade, and there is no basis to buy NO because the NO price is also close to fair.",
  "timeline_summary": "Newest useful evidence is post-event: major sources report Mexico has reached the knockout rounds and has improved in team rankings, while odds sources show Mexico as an underdog versus England. One secondary/aggregator item claims Mexico advanced to the quarterfinals, but this conflicts with stronger sources indicating an England matchup in the last 16, so it is not treated as decisive.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Evidence includes strong major-source coverage but also conflicting secondary/aggregator reports and mostly odds/roundup sources; the title outcome remains several matches away.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "2026 FIFA Men's World Cup: How Mexico made the Round of 32 - The Athletic - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMitwFBVV95cUxQbmZ6bUdRUXBFOHRGcHlSMWZhLXZqVFRNeWxMSDJEX2pXMDd3NURxU2Nxa2Zmd2IwYjVZYl9qQk5NalozY092Z0R3MnI0S3NVZ3QxLVYwRXN6bTk2Mi1YaWNDWURhNnEtU2ZRc2Y1Wmh5OVA3aGNEcm94VzBXWlRZTmF6SUItOWZXYXYtSlhoNUJGNWR2bDlfWDFyWWNSeFhBdnZIMnBYYXRXaXItemFTY2t0b3hpcm8?oc=5",
      "summary": "Major-source report indicates Mexico successfully reached the knockout stage, keeping the YES outcome alive."
    },
    {
      "source": "news",
      "title": "World Cup 2026: Mexico rampant at Azteca - could England be next in la...
```

## 6. Will Belgium win the 2026 FIFA World Cup?

- Top market ID: `558946`
- Condition ID: `0x32cfa52198e85e070d1b17d1b53c5c3a6aaae7736cdc33fa6aa04d353f0c2811`
- YES/NO price: `0.0155` / `0.9845`
- Duration: `75229 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/55e41f49-0529-402e-abbe-4d9c71440505.json`

### Market Selection
- Selected ID: `558946`
- Selected condition: `0x32cfa52198e85e070d1b17d1b53c5c3a6aaae7736cdc33fa6aa04d353f0c2811`
- Selected question: Will Belgium win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Belgium, 2026 FIFA World Cup, World Cup winner, Belgium national football team, 2026`
- Queries:
  - Belgium 2026 FIFA World Cup winner odds
  - Will Belgium win the 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup outright winner Belgium
  - Belgium national football team 2026 World Cup chances

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Belgium 2026 FIFA World Cup winner odds | 10 | 26 | news:ok(25), reddit:ok(1) |
| Will Belgium win the 2026 FIFA World Cup prediction market | 10 | 15 | news:ok(15), reddit:ok(0) |
| 2026 FIFA World Cup outright winner Belgium | 10 | 15 | news:ok(15), reddit:ok(0) |
| Belgium national football team 2026 World Cup chances | 10 | 25 | news:ok(16), reddit:ok(9) |

### Evidence Quality
- Results: `40` total, `40` dated, `39` fresh within 7d, `40` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-06-15T07:00:00+00:00` to `2026-07-02T07:11:01+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=6, market_data_or_odds=21, aggregator=13`
- Top publishers: `FOX Sports=8, The New York Times=5, Squawka=4, USA Today=4, Yahoo Sports=3, Crypto Briefing=2, WFIN=2, talkSPORT=2`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-07-02T04:38:00Z | United States vs. Belgium 2026 World Cup odds: Americans in a toss-up to make quarterfinals - The New York Times | https://news.google.com/rss/articles/CBMikwFBVV95cUxPQkoyVnFtRzhFRXh5Y19SR1JQbTd0d2ZOM3BDYm9iQjBKbng5eVIzdzFCN3g5UGZrdExIdXhHckY5aUhFR3pHdWRfMThIVThfX2hGNnNzaWV4U2lqQy1BMk1BTHozYklNNS1sSnlDdi1zd05ReXVCaGx3OXpqZjJaamZnMmZvQnlYWWdQckJQNGFVR1E?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-02T04:38:00Z | United States vs. Belgium 2026 World Cup odds: Americans in a toss-up to make quarterfinals - The New York Times | https://news.google.com/rss/articles/CBMikwFBVV95cUxPQkoyVnFtRzhFRXh5Y19SR1JQbTd0d2ZOM3BDYm9iQjBKbng5eVIzdzFCN3g5UGZrdExIdXhHckY5aUhFR3pHdWRfMThIVThfX2hGNnNzaWV4U2lqQy1BMk1BTHozYklNNS1sSnlDdi1zd05ReXVCaGx3OXpqZjJaamZnMmZvQnlYWWdQckJQNGFVR1E?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-02T07:03:20Z | USMNT vs Belgium in the World Cup. All you need to know about round of 16 opponents - The New York Times | https://news.google.com/rss/articles/CBMigAFBVV95cUxObFkzR3hTUkxSeWhTcklVbDdHY3dGT1h1b0J1THlJQm1oVjBrZWZkdDRQc0lLQWN3eXYzdnNUcHU0WWhaeGoyeFVOMjFaVUh5Y3JaUHA5OFFieDJwU0NUSTc1SkRaelN2RzBZeUpBNG91M2dOYUZ3eFlYMTN0OTNwdg?oc=5 |
| news | Al Jazeera | wire_or_major | 2026-07-01T09:23:48Z | FIFA World Cup: Wednesday schedule, predictions and bracket update - Al Jazeera | https://news.google.com/rss/articles/CBMipAFBVV95cUxQdGxjdFg1X3NHLXlzeHFEZUdGMC1DUjZ5UGp3TWMzOGQ5N3k5Qk44THJNcjZNNTdQRk1pVG9lbEd6Rkh2enhDTzFNWTNXMWhfaU8zbEdOSVRqSDI5bnhYbXd5VVJPYjF2ZV9GQ29hS2VlM3J3YzZ3T0xkc1hIRFc5WldyY1ZMengwTlF3WGV1TzNQR0J5OEQ3cUNyS2wxT2JadXNaUNIBqgFBVV95cUxNMC0weVlCTmJvaFhlZDFOdHFqNVlEQkEwX2N5SFZya2dsRU90YkNHTTRKTXh3SHp1ZmZncVpYUjRwbmxqR0F2TGFxcVZic1QxR0o0cFVpbUtxMUdTVmFqcTJjQVpjM3BwNlFpSWJUVlZ5cjUzWkdyYUgzTVRSX0QtODhxMGNDZ0dMWUVFMXFpSWFOWGw5SkVRc3RkTU05WWhiQ3hWd0JBb2RLUQ?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-02T07:03:20Z | USMNT vs Belgium in the World Cup. All you need to know about round of 16 opponents - The New York Times | https://news.google.com/rss/articles/CBMigAFBVV95cUxObFkzR3hTUkxSeWhTcklVbDdHY3dGT1h1b0J1THlJQm1oVjBrZWZkdDRQc0lLQWN3eXYzdnNUcHU0WWhaeGoyeFVOMjFaVUh5Y3JaUHA5OFFieDJwU0NUSTc1SkRaelN2RzBZeUpBNG91M2dOYUZ3eFlYMTN0OTNwdg?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0180`
- Confidence: `0.6200`
- Edge: `0.0025`
- Reasoning: Belgium is still alive and has reached the Round of 16, but the current market price already broadly reflects a low outright-title chance. The newest evidence points to Belgium facing the United States in a near toss-up or with the USA slightly favored, meaning Belgium has substantial immediate elimination risk before even reaching the quarterfinals. There is no strong, timely, high-quality evidence that Belgium's true title probability is materially above or below 1.55%, and the estimated edge is far below the conservative trading threshold.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.018,
  "market_probability": 0.0155,
  "edge": 0.0025,
  "confidence": 0.62,
  "reasoning": "Belgium is still alive and has reached the Round of 16, but the current market price already broadly reflects a low outright-title chance. The newest evidence points to Belgium facing the United States in a near toss-up or with the USA slightly favored, meaning Belgium has substantial immediate elimination risk before even reaching the quarterfinals. There is no strong, timely, high-quality evidence that Belgium's true title probability is materially above or below 1.55%, and the estimated edge is far below the conservative trading threshold.",
  "timeline_summary": "Post-event evidence from July 1-2 indicates Belgium advanced past Senegal into the Round of 16. Newer July 2 reports frame USA vs Belgium as a toss-up or slight USA-favored matchup. These are current post-advancement facts plus pre-match odds, not decisive evidence of Belgium being undervalued to win the tournament.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Evidence is largely odds articles and aggregators, with limited direct high-quality outright-title pricing; newest facts establish Belgium is alive but not a strong title favorite.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "USMNT vs Belgium in the World Cup. All you need to know about round of 16 opponents - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMigAFBVV95cUxObFkzR3hTUkxSeWhTcklVbDdHY3dGT1h1b0J1THlJQm1oVjBrZWZkdDRQc0lLQWN3eXYzdnNUcHU0WWhaeGoyeFVOMjFaVUh5Y3JaUHA5OFFieDJwU0NUSTc1SkRaelN2RzBZeUpBNG91M2dOYUZ3eFlYMTN0OTNwdg?oc=5",
      "summary": "Major-source report indicates Belgium is in the Round of 16 against the United States, confirming Belgium remains eligible to win the tournament."
    },
    {
      "source": "news",
      "title": "Belgium advances to World Cup Round of 16 after comeback win over Senegal - Crypto Briefing",...
```

## 8. Will Paraguay win the 2026 FIFA World Cup?

- Top market ID: `558956`
- Condition ID: `0x675bba4df50fd123f7fbfbafa67e9b75f4092d85ce0f9148ce78fc945964c856`
- YES/NO price: `0.0015` / `0.9985`
- Duration: `71816 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/1f48509a-d1e8-4dc3-b606-2e4bcbfba412.json`

### Market Selection
- Selected ID: `558956`
- Selected condition: `0x675bba4df50fd123f7fbfbafa67e9b75f4092d85ce0f9148ce78fc945964c856`
- Selected question: Will Paraguay win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Paraguay, 2026 FIFA World Cup, FIFA World Cup winner, Paraguay national football team, World Cup 2026`
- Queries:
  - Paraguay win 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup winner odds Paraguay
  - Paraguay national football team 2026 World Cup odds
  - Will Paraguay win the 2026 FIFA World Cup
  - 2026 FIFA World Cup outright winner Paraguay

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Paraguay win 2026 FIFA World Cup prediction market | 10 | 16 | news:ok(15), reddit:ok(1) |
| 2026 FIFA World Cup winner odds Paraguay | 10 | 16 | news:ok(15), reddit:ok(1) |
| Paraguay national football team 2026 World Cup odds | 10 | 18 | news:ok(15), reddit:ok(3) |
| Will Paraguay win the 2026 FIFA World Cup | 10 | 49 | news:ok(30), reddit:ok(20) |

### Evidence Quality
- Results: `40` total, `40` dated, `40` fresh within 7d, `40` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-06-27T22:38:49+00:00` to `2026-07-02T06:38:06+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=3, subject_specialist=1, market_data_or_odds=16, aggregator=18, unknown_or_secondary=2`
- Top publishers: `Crypto Briefing=4, FOX Sports=4, Bleacher Report=3, Yahoo Sports=3, CBS Sports=2, NBC Sports=2, New York Post=2, 98.5 The Sports Hub=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | BBC | wire_or_major | 2026-06-30T03:00:39Z | World Cup 2026: Paraguay shock Germany to win penalty shootout - BBC | https://news.google.com/rss/articles/CBMiZ0FVX3lxTE1ranRKQnlrLXhYc0syRXg2dWlWUXhabnBraDc3XzQtcWRmb1BsUzR6WFlRVTgxOFVoamh2eDAyZ3ktaXhwai16Q2dQbzkwa3FvWGVZa0JIeWxWSEJaeGRFX2d5N0oyR3c?oc=5 |
| news | Al Jazeera | wire_or_major | 2026-06-30T02:33:39Z | Paraguay shock Germany in shootout win for one of all-time World Cup upsets - Al Jazeera | https://news.google.com/rss/articles/CBMiugFBVV95cUxPRWxJMVFhZ1V3cDlPZ0ZPMUlkcW50MXBKdHNKdmM1STNzWHJBcFptajc2TFl0MHZGZUtzdFZ2VGE0Y3RpMFRheDVTTExPTnVmVmlVdmp6S1dDSzBjVHFaTmdNcXJPQk5NX05LczNvTEVfV3hMWThhYzJMZUQ5YmxaTUMyQ3FPZ2hJSDdPYTRySGk0N3JWNnNQRHBNUWV6MzVhMzlFU3pMYlpnTG9CekVqdGVESTJNaUVtNXfSAb8BQVVfeXFMTmtQbTdZY3BIZ2xXSjBWY29UNDEyWVVneTAzX0xRTFJ4NFgzeWtHMzZrLTJselBXZ1J2Q1Naa29reWVzT3llUFJNNnJDN3F5SEgyelFiaHg4YkVuTURMVmgwem1kdGRLNjZaSUZOaUNmSngyLUJuYXhYS05DVTJfMWM0NTVQbERjWVBMNDRIVFI0OXhFZXl6MVJjRVNmaG9CS1lndHI2Q19kS2kteExqVTdfVWxjeDMwUndhZVBBb1k?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-01T14:00:18Z | USMNT vs. Bosnia World Cup mega-preview: Predictions, odds, must-reads and more - The Athletic - The New York Times | https://news.google.com/rss/articles/CBMixgFBVV95cUxQTmtlWHhYaTZHVkRTR253SVRWdjU0YXJsQy02WUxRbDJ6Qmd3TDN0RXRldFFTS3pYWGpOeUpJQ0Q3YVBKWVAteVpjSl9PTHVBWEdTNFd6czJRNEJBWFFyWE83TEVpdWhLZFJkdXlhbW1BQ2Z6Xzd0NnhRQ0xkV1lmSmdhVUlPMFZpb0EwaGhWeEpzaDMzOG94Q1E3MXZBdFBEN21ub2N0ZXFGa1U2TVVEMk1IUGowNDhTYmZFMU5STHZ4eEdVVmc?oc=5 |
| news | ESPN | subject_specialist | 2026-07-02T04:42:00Z | 2026 FIFA World Cup match schedule: Fixtures, results, features - ESPN | https://news.google.com/rss/articles/CBMi0AFBVV95cUxNazBRZDFsYjkyM1lXUGRBZzU2c3FfaHdOTWNtTUZGMWZhR1FCdDd1LTJ5U0VBN1FHbFZWRndrMzZVUTNGUFZqa3A5U3pLT1lreXNMZllmU2pPQUFFOGhCTEJoZHlnWFM3VU1xM0ZxNWJiZG4zMTA5OTZqQUlzUGp3Zm1tSXpWeGViTEFvdUVaaTgtcVdUTnZqX2F3eFdKWnNsTHBFRUl3OVVxTF91TE5udTZlNVF5UTFoU2hpdjJjSDdKZE5JNV9XNENMS290NWtu?oc=5 |
| news | DraftKings Network | market_data_or_odds | 2026-06-29T01:12:00Z | Opening odds for Germany vs. Paraguay in the 2026 FIFA World Cup Round of 32 - DraftKings Network | https://news.google.com/rss/articles/CBMivAFBVV95cUxOVmw1NzEzUVBDdmNKWmNrNVAxTWFNc2dkSldOLTJNYjlqaS0taDNQYjhOVnU5WS1kSGlWaUdiTFYwbEJxeDFCSk1mT21jUi1tX1dxMXhfUkRsN05rc1NaVU1mdmFCZzRtRy1WdU5BRnVYeDgta3VYcFh2S3JBdjFuRUdwa3FfeWd3Q2ZIZDBPUkJRZ2xOSTF3eFk2bkpUd2tHQ0V6YTlXTE8ycUUxYU1qeGJ6ZG9JNjREMXZaYg?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0060`
- Confidence: `0.7000`
- Edge: `0.0045`
- Reasoning: Paraguay appear to still be alive after a major Round of 32 upset over Germany, so the YES probability is likely above the very low 0.15% market price. However, they remain a long-shot outright winner, with a difficult Round of 16 matchup against France and no decisive high-quality evidence implying anything close to an 8 percentage-point edge. Capital preservation favors no trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.006,
  "market_probability": 0.0015,
  "edge": 0.0045,
  "confidence": 0.7,
  "reasoning": "Paraguay appear to still be alive after a major Round of 32 upset over Germany, so the YES probability is likely above the very low 0.15% market price. However, they remain a long-shot outright winner, with a difficult Round of 16 matchup against France and no decisive high-quality evidence implying anything close to an 8 percentage-point edge. Capital preservation favors no trade.",
  "timeline_summary": "Post-event major-source reports from June 30 say Paraguay beat Germany on penalties. Newer July 1-2 bracket/odds items indicate Paraguay are set for a Round of 16 match against France, while France remain among the leading favorites. Older pre-match Germany-Paraguay odds are stale and superseded.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Valuation evidence is mostly odds/aggregator-based and lacks official bracket confirmation or precise current outright prices; edge is small in absolute terms.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "World Cup 2026: Paraguay shock Germany to win penalty shootout - BBC",
      "url": "https://news.google.com/rss/articles/CBMiZ0FVX3lxTE1ranRKQnlrLXhYc0syRXg2dWlWUXhabnBraDc3XzQtcWRmb1BsUzR6WFlRVTgxOFVoamh2eDAyZ3ktaXhwai16Q2dQbzkwa3FvWGVZa0JIeWxWSEJaeGRFX2d5N0oyR3c?oc=5",
      "summary": "Major-source post-event report that Paraguay eliminated Germany via penalty shootout, confirming Paraguay remained alive past the Round of 32."
    },
    {
      "source": "news",
      "title": "Paraguay shock Germany in shootout win for one of all-time World Cup upsets - Al Jazeera",
      "url": "https://news.google.com/rss/articles/CBMiugFBVV95cUxPRWxJMVFhZ1V3cDlPZ0ZPMUlkcW50MXBKdHNKdmM1STNzWHJBcFptajc2TFl0MHZGZUtzdFZ2VGE0Y3RpMFRheDVTTExPTnVmVmlVdmp6S1dDSzBjVHFaTmdNcXJPQk5NX05LczNvTEVfV3hMWThhYzJMZUQ5YmxaTUMyQ3FPZ2hJSDdPYTRySGk0N3JWNnNQRHBNUWV6MzVhMzlFU3pMYlp...
```

## 13. Will France win the 2026 FIFA World Cup?

- Top market ID: `558936`
- Condition ID: `0x9b6fef249040fd17e9c107955b37ac2c3e923509b6b0ff01cc463a331ddeb894`
- YES/NO price: `0.3505` / `0.6495`
- Duration: `90504 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/0bbbb86d-74c3-4e66-9106-c38892f4321d.json`

### Market Selection
- Selected ID: `558936`
- Selected condition: `0x9b6fef249040fd17e9c107955b37ac2c3e923509b6b0ff01cc463a331ddeb894`
- Selected question: Will France win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `France, 2026 FIFA World Cup, FIFA World Cup 2026 winner, France national football team, World Cup champion 2026`
- Queries:
  - France 2026 FIFA World Cup winner prediction market
  - Will France win the 2026 FIFA World Cup odds
  - 2026 FIFA World Cup winner France odds
  - France national football team World Cup 2026 chances
  - FIFA World Cup 2026 outright winner betting odds France

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| France 2026 FIFA World Cup winner prediction market | 10 | 18 | news:ok(15), reddit:ok(5) |
| Will France win the 2026 FIFA World Cup odds | 10 | 22 | news:ok(15), reddit:ok(9) |
| 2026 FIFA World Cup winner France odds | 10 | 19 | news:ok(15), reddit:ok(6) |
| France national football team World Cup 2026 chances | 10 | 37 | news:ok(28), reddit:ok(10) |

### Evidence Quality
- Results: `40` total, `40` dated, `40` fresh within 7d, `40` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-06-28T11:00:00+00:00` to `2026-07-02T09:00:56+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=6, subject_specialist=2, market_data_or_odds=21, aggregator=10, unknown_or_secondary=1`
- Top publishers: `FOX Sports=11, The New York Times=6, Bergen Record=3, Crypto Briefing=3, Squawka=3, Bleacher Report=2, CBS Sports=2, ESPN=2`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-07-02T04:01:24Z | 2026 World Cup forecast: Latest odds and updates - The Athletic - The New York Times | https://news.google.com/rss/articles/CBMitgFBVV95cUxOdHJ0aEVaZkV1cm96c1RHYnJ2cml5M2FtLUpBNEdnR3ZsSGxuYW5Lay1PYlBkMERlS19tN0UzdDZ2bTl3a0tOTF9lRm5CeXdBcnlJNU56alZOT0l6cmU3UjkzcDY0UEhKbXNEWVEzMzMyWVYyUmUtZVZJbHFTMG5TbllVRE8tV0w1enNSaUZfSjN5STlNN3lJOGN2MmItX0VPYlYxem9nX3Y0OU5LY1lIWXQ3LUgydw?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-01T11:41:00Z | World Cup odds, picks for Tuesday’s knockout games including France and Mexico - The Athletic - The New York Times | https://news.google.com/rss/articles/CBMikAFBVV95cUxOTjhjdnpsS0NGblMyWWVvemdRN2cta0FqMlFBTkEzTlMyYkQ2Z0M3NTcyM1FPS3dVZWFfUnRVOVVKb3MzdjBLOWFJNVd3ZnF2YmhlT2dSaE9WckdIVWh4NVFLZG5lRDMyVHkwdkF5WGdwR2hGeEJtVXk5Ty11RF9Lbkw2SjhZbVR5MDNTMFM0Yms?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-01T11:41:00Z | World Cup odds, picks for Tuesday’s knockout games including France and Mexico - The Athletic - The New York Times | https://news.google.com/rss/articles/CBMikAFBVV95cUxOTjhjdnpsS0NGblMyWWVvemdRN2cta0FqMlFBTkEzTlMyYkQ2Z0M3NTcyM1FPS3dVZWFfUnRVOVVKb3MzdjBLOWFJNVd3ZnF2YmhlT2dSaE9WckdIVWh4NVFLZG5lRDMyVHkwdkF5WGdwR2hGeEJtVXk5Ty11RF9Lbkw2SjhZbVR5MDNTMFM0Yms?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-01T18:35:56Z | 2026 FIFA Men's World Cup: How France made the Round of 32 - The New York Times | https://news.google.com/rss/articles/CBMitwFBVV95cUxNY19BRjhGNk82SGNUWXdHRjlmb2doSE5jMVJnWGx4Y05BZ0VEV1hpN3J1VHNjMWVJaFV5VkNtQ3FVQXJ2STBrcDhndzByQXpyU3Fqc0FvcjlhMGlPRTFtdE1OTFhaczU2UGIydW9XcGpXOHlqMXBWQVVxSmowQk9PdGJ0M3I1b2pTcFNhU3JxWnB0UjEzOGU1c2wxc1RTbG9QbnpITU1MVHlXU1l4UXRVTzVmd0VEVTQ?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-01T13:35:00Z | In a World Cup of chaos, France look unstoppable - The Athletic - The New York Times | https://news.google.com/rss/articles/CBMihwFBVV95cUxNZzBoa0pXVUFsZlVqRkZOUEFweU5sZTFONGU4bl9jNWNYTGJGbUpqaGx0STY3ZDBWUGM2c2dyOEVBc2pZcDN3d1NrLUhYNTlnZjVIY2ZXbXJhWUtrY3oxeFJSSTRZclZaSWZGWmM5U2RhOGZZMExEV2Y2WWpwR1FUTkgtLUlSaFU?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.3400`
- Confidence: `0.6200`
- Edge: `-0.0105`
- Reasoning: France appears to have advanced from the Round of 32 and is widely described as the tournament favorite, with Germany reportedly eliminated and odds moving in France's favor. However, an outright World Cup win still requires multiple knockout wins, and the current YES price around 35% already reflects France's favorite status. The estimated probability is close to market, so there is no conservative edge for either side.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.34,
  "market_probability": 0.3505,
  "edge": -0.0105,
  "confidence": 0.62,
  "reasoning": "France appears to have advanced from the Round of 32 and is widely described as the tournament favorite, with Germany reportedly eliminated and odds moving in France's favor. However, an outright World Cup win still requires multiple knockout wins, and the current YES price around 35% already reflects France's favorite status. The estimated probability is close to market, so there is no conservative edge for either side.",
  "timeline_summary": "Newest relevant evidence is post-event reporting from July 1-2 indicating France beat Sweden and advanced, plus current odds/forecast articles naming France as the favorite. The next known fixture appears to be France vs Paraguay in the Round of 16, so the tournament is still unresolved.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Evidence includes some strong publishers, but much of it is odds/forecast coverage and aggregator headlines rather than official tournament confirmation or detailed team-news analysis.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Mbappe's World Cup brace sends France past Sweden and crypto prediction markets into overdrive",
      "url": "https://news.google.com/rss/articles/CBMiekFVX3lxTE1mdmFENHA1M0F6YlIzV1F6TFZKQ3Y3aVhkZFJJYkJPcXprM2ktSXU5RGpjam5DVzNQelZqS0VpRnEtT2tYZjNxNnNyRXc4c2lGOTRYR1BBNEl3Z1h6Zm9YWEpqV3cwT01VdkNoRi1tcVN1cXYtcjdBaXln?oc=5",
      "summary": "Post-event headline indicates France defeated Sweden, likely moving further into the knockout stage."
    },
    {
      "source": "news",
      "title": "In a World Cup of chaos, France look unstoppable",
      "url": "https://news.google.com/rss/articles/CBMihwFBVV95cUxNZzBoa0pXVUFsZlVqRkZOUEFweU5sZTFONGU4bl9jNWNYTGJGbUpqaGx0STY3ZDBWUGM2c2dyOEVBc2pZcDN3d1NrLUhYNTlnZjVIY2ZXbXJhWUtrY3oxeFJSSTRZclZaSWZGWmM5U2RhOGZZMExEV2Y2WWpwR1FUTkgtLUlSaFU?oc=5",
      "sum...
```

## 14. Will Algeria win the 2026 FIFA World Cup?

- Top market ID: `558969`
- Condition ID: `0x5a59d269c2b5108cd2f64c624e46ee2c8b5cfd88b882582565f927918315b6aa`
- YES/NO price: `0.0005` / `0.9995`
- Duration: `60755 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/419347dd-5619-4726-ab87-f47a0e62faf0.json`

### Market Selection
- Selected ID: `558969`
- Selected condition: `0x5a59d269c2b5108cd2f64c624e46ee2c8b5cfd88b882582565f927918315b6aa`
- Selected question: Will Algeria win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Algeria, 2026 FIFA World Cup, FIFA World Cup winner, Algeria national football team, World Cup 2026`
- Queries:
  - Algeria win 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup winner odds Algeria
  - Algeria national football team World Cup 2026 qualification
  - FIFA World Cup 2026 outright winner Algeria odds
  - Will Algeria win the 2026 World Cup

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Algeria win 2026 FIFA World Cup prediction market | 10 | 16 | news:ok(16), reddit:ok(0) |
| 2026 FIFA World Cup winner odds Algeria | 10 | 15 | news:ok(15), reddit:ok(0) |
| Algeria national football team World Cup 2026 qualification | 10 | 23 | news:ok(16), reddit:ok(7) |
| FIFA World Cup 2026 outright winner Algeria odds | 10 | 15 | news:ok(15), reddit:ok(0) |

### Evidence Quality
- Results: `40` total, `40` dated, `40` fresh within 7d, `40` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-06-26T15:15:00+00:00` to `2026-07-02T09:27:04+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=6, subject_specialist=1, market_data_or_odds=20, aggregator=13`
- Top publishers: `Squawka=10, FOX Sports=3, The New York Times=3, Crypto Briefing=2, DeFi Rate=2, Yahoo Sports=2, bolavip.com=2, Al Jazeera=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | Al Jazeera | wire_or_major | 2026-06-27T09:37:39Z | FIFA World Cup 2026: Saturday schedule, Round of 32 standings, predictions - Al Jazeera | https://news.google.com/rss/articles/CBMitAFBVV95cUxNSFI0X0JUMm5yRVRYUXgtYWVnWktZbVhsVnlvN3k0ZjNSNmZxZ3Awb0ppXzVLeDByUU90Y3F4UkRjc2JyRGd6MWJpYzJDWTB3WVVIdFZIZkRtUWJuVlBnbEpEUzFISU5yNEJOMW02YXVseHd4U1NzaGV5YmEzUjhGSWlMNmtxWTBkR0xJQ1NRS0Y4YnRYUFZFN1lEa2VJdnBKMHdyckpGaExIR0U5YUsxWVVjN0TSAboBQVVfeXFMTmpnR1VjdzRnZFpSdXBqX3NzNU5LZmlkdE5wZjA3ZGk3UlM5M0NuZmZlZVVSUHFTUzVtaWY1VHJ3a3lRSzE1aXZPMGQ4YnY5Y2ViT3MxenJaRU9DbUtWbVZWS3B2QjI1ZUFfN0Ita0xOX2lQdUw2WEs0YktSbkVQdW15QUhsWjk4SDgtZU9vVkxaX1d3akxOZ0ViUnRoTTJUZmJoRkRQZFZQeWRnN0cyZ1VhREpncDFobUNR?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-02T07:11:01Z | Mexico into the top six: Re-ranking the 48 World Cup teams after day 20 - The Athletic - The New York Times | https://news.google.com/rss/articles/CBMihwFBVV95cUxPdEVvWWlYZURjWm91RmNiUkpZUUtPWnV2aXhQMENGQzhaOGFIcDFzbmNfaWRINWNMd2oyTGhKSTJfWVFhT2NwdkVfZWVwVUN4NHVZSC1Gb3JIQy1XWFZFaDd4T3RkRm4ycGgwbnZ2aDU5cHdUdFBQU3lJWEMwd2VvZ0tUVkhtQ00?oc=5 |
| news | The Guardian | wire_or_major | 2026-06-28T16:59:00Z | Late drama sends Austria and Algeria into World Cup knockouts to break Iran hearts - The Guardian | https://news.google.com/rss/articles/CBMimwFBVV95cUxQYzlBTXlaNGJkeEZialNrdV9IOTVnSGY3TGJ4OU5feDFSTlNIaU40VjUzY3VGRnZxTXQ4d3dILTRUSG9POWZ2VG5NTzd6ZDFXNUdpZWwyaDc5djYxdG1oakRqS2szdnE3aEtXN0h5TWllMk4xbU8xSE1Vc0tSMXFvQjJ3RmcxNC1OYzl0MmowTGtlZkV3UU05TW9ZOA?oc=5 |
| news | BBC | wire_or_major | 2026-06-29T14:17:14Z | Africa's World Cup success leaves Asia looking for answers - BBC | https://news.google.com/rss/articles/CBMiZ0FVX3lxTE9ya1Btc3psWFgxaldncU9QVHoxTklBWl82RWEtQXdJTjVrNFZXV0IwODdnc0lRcm1rX3ctbFJLcVg4LXJ6Q0NsR2F1Z1oybWN6SVl0dWlpYVV4U2U5cXB2NkxqTU1EYmM?oc=5 |
| news | The New York Times | wire_or_major | 2026-06-28T07:00:00Z | Explained: Why winning a World Cup game could put these teams at a disadvantage - The Athletic - The New York Times | https://news.google.com/rss/articles/CBMiogFBVV95cUxQVFcwcjItMktYRU92Um9jeW5KS2c0dnZrTEp1MFUwNjc5TV9nVThSUU1EYVQxWTJpU0FsdXBmX1FIR0JjbnlQemRFREtUTFI5UGxnRTZTZy1lS3hIUDdoYlRFcDQ1RGhZNnN4Yy1TeTM2MTdHVnFxZUV0RjU0V2QyTjVpMnpGTHRZQTI5cW9NS0pRVUJSamsxVG5MMlNuUmVicEE?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0030`
- Confidence: `0.6800`
- Edge: `0.0025`
- Reasoning: Algeria appear to still be alive in the 2026 World Cup knockout stage, so the YES probability is not zero and is likely above the 0.05% market price. However, they remain a major longshot that would need to win multiple knockout matches, and the estimated edge is far below the 8 percentage-point threshold required for a conservative buy_yes. Buying NO at 99.95% also offers essentially no margin of safety while Algeria are still alive. Capital preservation favors no trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.003,
  "market_probability": 0.0005,
  "edge": 0.0025,
  "confidence": 0.68,
  "reasoning": "Algeria appear to still be alive in the 2026 World Cup knockout stage, so the YES probability is not zero and is likely above the 0.05% market price. However, they remain a major longshot that would need to win multiple knockout matches, and the estimated edge is far below the 8 percentage-point threshold required for a conservative buy_yes. Buying NO at 99.95% also offers essentially no margin of safety while Algeria are still alive. Capital preservation favors no trade.",
  "timeline_summary": "Post-event major-source evidence from June 28 says Algeria advanced to the knockouts. Newer July 2 evidence is mostly previews/odds articles for Switzerland vs Algeria, indicating Algeria have not yet been eliminated but are still only in an early knockout round. No current official or major-source result establishes them as eliminated or as a serious title favorite.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Current status is supported by major sources, but the latest match-specific evidence is mostly aggregator/odds-preview material and does not provide a decisive probability model.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Late drama sends Austria and Algeria into World Cup knockouts to break Iran hearts - The Guardian",
      "url": "https://news.google.com/rss/articles/CBMimwFBVV95cUxQYzlBTXlaNGJkeEZialNrdV9IOTVnSGY3TGJ4OU5feDFSTlNIaU40VjUzY3VGRnZxTXQ4d3dILTRUSG9POWZ2VG5NTzd6ZDFXNUdpZWwyaDc5djYxdG1oakRqS2szdnE3aEtXN0h5TWllMk4xbU8xSE1Vc0tSMXFvQjJ3RmcxNC1OYzl0MmowTGtlZkV3UU05TW9ZOA?oc=5",
      "summary": "Major-source post-event report indicates Algeria advanced to the knockout stage, keeping the YES outcome alive."
    },
    {
      "source": "news",
      "title": "Switzerland vs Algeria Prediction: World Cup 2026 Match Preview - Opta Analyst",
      "url": "https://news.google.com/r...
```

## 19. Will Austria win the 2026 FIFA World Cup?

- Top market ID: `558975`
- Condition ID: `0xfe230d510eaf545198c0d62bb17871e5fe8989f1b19aa54c0c062b858360987c`
- YES/NO price: `0.0015` / `0.9985`
- Duration: `51378 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/51f3e0fd-05c3-41ce-83d8-8b5bf7eda1b8.json`

### Market Selection
- Selected ID: `558975`
- Selected condition: `0xfe230d510eaf545198c0d62bb17871e5fe8989f1b19aa54c0c062b858360987c`
- Selected question: Will Austria win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Austria, 2026 FIFA World Cup, FIFA World Cup 2026 winner, Austria national football team, World Cup 2026`
- Queries:
  - Austria win 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup winner Austria odds
  - Austria national football team 2026 World Cup chances
  - FIFA World Cup 2026 outright winner Austria
  - Will Austria win the 2026 FIFA World Cup

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Austria win 2026 FIFA World Cup prediction market | 10 | 15 | news:ok(15), reddit:ok(0) |
| 2026 FIFA World Cup winner Austria odds | 10 | 15 | news:ok(15), reddit:ok(0) |
| Austria national football team 2026 World Cup chances | 10 | 19 | news:ok(15), reddit:ok(5) |
| FIFA World Cup 2026 outright winner Austria | 10 | 15 | news:ok(15), reddit:ok(0) |

### Evidence Quality
- Results: `40` total, `40` dated, `40` fresh within 7d, `40` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-06-26T22:02:00+00:00` to `2026-07-02T09:02:12+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=4, subject_specialist=1, market_data_or_odds=22, aggregator=13`
- Top publishers: `Squawka=11, FOX Sports=3, The New York Times=3, Yahoo Sports=3, USA Today=2, Al Jazeera=1, CBS Sports=1, Coinbase=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-07-01T17:41:38Z | 2026 FIFA Men's World Cup: How Austria made the Round of 32 - The New York Times | https://news.google.com/rss/articles/CBMiuAFBVV95cUxQd01CaGRIZUtLYm9WeE02NWdLbGtWT1Bmc3ZlY2lvQU1KVTNieVFRUFh2STJ5WGk0T1hLZ2U5N080WjdLM2tvN0tBeXpOem1hbkFVZEFiZUlpblZ0Yk4tSk5oWVNKZVJKZnhBT0plSUhLcF9hbU9ENGhGREZmYzlaT2kxdm1HaE45VmlXSmRZbWhPcFgxZ0RJY0FpWjY3MGRpMWh3cXpmVGh4TGFWSHI1MnlGQmV3NDRV?oc=5 |
| news | Al Jazeera | wire_or_major | 2026-07-02T07:35:03Z | Spain vs Austria: World Cup Round of 32 – Preview, predictions, team news - Al Jazeera | https://news.google.com/rss/articles/CBMirwFBVV95cUxOdHdRejhzWkhHbG5Fd2VvY1JVVnY4U2VxN0VTdUh1R0M5MjVKN1hIM1JWU3UzbkVFcVd1M0NSYXJPSk02OV80RUwza04tbndJalAzQ1oxYnRlWHZSTFA3R0c3bXlRbEhJSE5lT2trM3YxX1VFVWVLT1JGbDc1V2VOWjZDYVZIUVNZWWNIYy12OEFfYy1jaWdVUnRhX01IUUhRcGRMNE5QU1JmaEx5aHZr0gG0AUFVX3lxTE80dmlBRERUc1hBbVEyN09uNks1UTlySl9yU3VuZm8wdHBoc2ZIS1JES2JKb3V2Y0ZoaS10bFJmLTZlWU8zRTBtbGtlUzZPRm5UR3RBYzRyTVZpM0ZnbmVULWxnbjFlRzJJZ1RGSWdWWVMxVnlGQnhuTlBubUhxWi1UMXZuTDRHdW9HSGdiVllucWtNM0N0X1hKdk40dVlhMGpOSi1LN1FVQ0NMcVVQNHRYQ0RGcQ?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-01T17:41:38Z | 2026 FIFA Men's World Cup: How Austria made the Round of 32 - The New York Times | https://news.google.com/rss/articles/CBMiuAFBVV95cUxQd01CaGRIZUtLYm9WeE02NWdLbGtWT1Bmc3ZlY2lvQU1KVTNieVFRUFh2STJ5WGk0T1hLZ2U5N080WjdLM2tvN0tBeXpOem1hbkFVZEFiZUlpblZ0Yk4tSk5oWVNKZVJKZnhBT0plSUhLcF9hbU9ENGhGREZmYzlaT2kxdm1HaE45VmlXSmRZbWhPcFgxZ0RJY0FpWjY3MGRpMWh3cXpmVGh4TGFWSHI1MnlGQmV3NDRV?oc=5 |
| news | The New York Times | wire_or_major | 2026-07-02T08:35:04Z | World Cup predictions, round of 32: Portugal vs Croatia, Spain vs Austria and rest of matchday 22 - The New York Times | https://news.google.com/rss/articles/CBMijwFBVV95cUxPNzhIWjBXNEo3Z0JOaDltTG05VFZoeVRZT1paVjRPTEM4QzZua1k5bHhnZTR5UFNNRzEzb0xtdjh6YjU0S29qSTBZYWdsQW40VDhEbUU0NTJJNEU5V0ZoaVhvN0Z6eG5Mam9GdUdSQ3ZKTVppa1BQejJlV1JoSXhoaXNtTDRJcEktQllSLTZMVQ?oc=5 |
| news | Sports Illustrated | subject_specialist | 2026-07-02T01:00:00Z | Spain vs. Austria—World Cup: Preview, Predictions and Lineups - Sports Illustrated | https://news.google.com/rss/articles/CBMilgFBVV95cUxPQXh5WEtaYUN1Qi1sa2l5UDNQUVpfVzd5WUhEaFNNZV9oVWdsX29WQWk4ZnEzazVWb3FRSmJHaEg2V0R2b0VYMG13MHU5SUpGbmVVZnlEOGx6UHdKNXZGRUZGeTVwaDdNeTdhUGUyVzQ4a0k0RHI2NGRnY3FPMG5ja1NiaHVsT01oMTVYajJoQndWM3BKRXc?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0012`
- Confidence: `0.6800`
- Edge: `-0.0003`
- Reasoning: Austria is still alive and has reached the Round of 32, so YES is not impossible. However, the newest evidence is pre-match preview material for Austria vs Spain, with Austria apparently facing a much stronger opponent immediately. The market price of 0.15% is already in the same very-low range as a conservative estimate of Austria's outright title chance. There is no capital-preserving edge: YES is far below the required edge threshold, and NO cannot offer an 8-point edge at a 99.85% price.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.0012,
  "market_probability": 0.0015,
  "edge": -0.0003,
  "confidence": 0.68,
  "reasoning": "Austria is still alive and has reached the Round of 32, so YES is not impossible. However, the newest evidence is pre-match preview material for Austria vs Spain, with Austria apparently facing a much stronger opponent immediately. The market price of 0.15% is already in the same very-low range as a conservative estimate of Austria's outright title chance. There is no capital-preserving edge: YES is far below the required edge threshold, and NO cannot offer an 8-point edge at a 99.85% price.",
  "timeline_summary": "Newest relevant evidence from 2026-07-02 is pre-event preview/prediction coverage for Spain vs Austria in the Round of 32. A 2026-07-01 New York Times item indicates Austria made the Round of 32. No post-event evidence shows Austria eliminated or advanced beyond Spain.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Evidence is mostly pre-event previews and betting/aggregator odds articles rather than official results or detailed outright pricing.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "2026 FIFA Men's World Cup: How Austria made the Round of 32 - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMiuAFBVV95cUxQd01CaGRIZUtLYm9WeE02NWdLbGtWT1Bmc3ZlY2lvQU1KVTNieVFRUFh2STJ5WGk0T1hLZ2U5N080WjdLM2tvN0tBeXpOem1hbkFVZEFiZUlpblZ0Yk4tSk5oWVNKZVJKZnhBT0plSUhLcF9hbU9ENGhGREZmYzlaT2kxdm1HaE45VmlXSmRZbWhPcFgxZ0RJY0FpWjY3MGRpMWh3cXpmVGh4TGFWSHI1MnlGQmV3NDRV?oc=5",
      "summary": "Major-source evidence that Austria reached the knockout stage, keeping the YES outcome live."
    },
    {
      "source": "news",
      "title": "Austria World Cup 2026 odds: Latest odds on Austria to win the World Cup - Squawka",
      "url": "https://news.google.com/rss/articles/CBMihAFBVV95cUxPS2VTNWtYNURPMC1OcGFPQ3RKbXZsRW80T08tUGRvWDFjaWlUek82bDFaMjVoTm1DaktsVUZLVDFPVnEzdEg2MFl1a...
```

## 23. Will Jesus Christ return before 2027?

- Top market ID: `703258`
- Condition ID: `0x0b4cc3b739e1dfe5d73274740e7308b6fb389c5af040c3a174923d928d134bee`
- YES/NO price: `0.0185` / `0.9815`
- Duration: `75726 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/9c669b8c-3553-4213-af75-229f10bdd0a0.json`
- Flags: `no_fresh_evidence`

### Market Selection
- Selected ID: `703258`
- Selected condition: `0x0b4cc3b739e1dfe5d73274740e7308b6fb389c5af040c3a174923d928d134bee`
- Selected question: Will Jesus Christ return before 2027?
- Matches top market: `true`

### Search Plan
- Keywords: `Jesus Christ, Second Coming, return of Christ, before 2027, 2027 prophecy, Christian eschatology`
- Queries:
  - Jesus Christ return before 2027 prediction market
  - Second Coming before 2027 odds
  - will Jesus return by 2027 prediction
  - 2027 Second Coming prophecy market
  - Christ return 2027 forecast

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Jesus Christ return before 2027 prediction market | 10 | 15 | news:ok(15), reddit:ok(0) |
| Second Coming before 2027 odds | 10 | 33 | news:ok(15), reddit:ok(20) |
| will Jesus return by 2027 prediction | 10 | 31 | news:ok(15), reddit:ok(17) |
| 2027 Second Coming prophecy market | 10 | 13 | news:ok(11), reddit:ok(2) |

### Evidence Quality
- Results: `40` total, `40` dated, `0` fresh within 7d, `5` recent within 30d, `6` older than 365d, `0` missing dates
- Time range: `2024-05-09T03:22:17+00:00` to `2026-06-23T07:00:00+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=4, market_data_or_odds=17, aggregator=14, social=5`
- Top publishers: `Legit.ng=5, reddit.com=5, 2oceansvibe News=2, Binance=2, Gizmodo=2, NewsNation=2, Odds Shark=2, Tribune Online=2`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-06-14T07:00:00Z | 2027 NBA championship odds: Spurs, Thunder co-favorites ahead of Celtics; Knicks listed fourth - The New York Times | https://news.google.com/rss/articles/CBMiugFBVV95cUxNUjF6Q2RqdmxtYUxGNHRmbHAyQjY3bEx0YTV1V3lrRWxiOFpzMGV4OEFCQ1FELU9Gdkw3bTJBOXp1bWVfVkx1VC05MmFjb2k5bHV6Z0pDNkl6dDFkdGt2LUJRNzJlZ3I3b3BjY1JjTEw1d0xLU2VTQk9CVkVtelFRVGFUYWhFeEZOcGlmTnNOekdEYnIzVFQwQ1dqNUxpeTRhLUxjcExBbXFPVE9zZHZ2VXpkSzBjd1BkZFE?oc=5 |
| news | CNBC | wire_or_major | 2026-06-08T07:00:00Z | Kalshi traders say Strait of Hormuz traffic won't return to normal before January - CNBC | https://news.google.com/rss/articles/CBMiuAFBVV95cUxOQm1Pbk13TFdWQ3Q3RzNDLXJSTjAyTVp2MTAxdWF5SFhtaXB6alZJZTFvMUFGRFJ3NWs5U29WdF9WZDREQTNFUFlnRExKaldCZFQwdG50QTJUNklHd0NSTmROVEJBdk5uU2pFNHpCWmppbURrbVRnck5pbjZLU1V0QWkzYmwtWFFrcnlKanlraFFwRmowVW9YclJaRkVHR3pJVWJ0T2NDeXdLVms2Qm5lMUpBTWlPN1JR0gG-AUFVX3lxTE0zMlF3d2dRbjhhRXFpSWtHLU52aGdXdWdOTDJvd0I0aV9PbGRGajdoN0RoNmlVa3JpNmJrS2w2dzVtZndES1prUlpud1NJZHBfek5LS25NZmZXa0JlOVNxQlIwczlzd1pIVHNoa0lDSXc3S203WU42bkdBbjNWWENzLUxIYWo1eUtxaWdmQnU2REdfVklSYjIwdi04bVdMRHNJd3d3b1VuYjhhVGxNTEQ1VldKSFQwZ1ZoX0g1VGc?oc=5 |
| news | CBS Sports | market_data_or_odds | 2026-06-23T07:00:00Z | NBA futures: How Giannis Antetokounmpo trade impacts 2027 NBA Finals, Eastern Conference and MVP odds - CBS Sports | https://news.google.com/rss/articles/CBMi1gFBVV95cUxNa25ZOTRicE1mSm1QX2pqQldSMlFHMHlTWTBuTDZkMlFkdWdzeW5VbGxfdkc1QWNLWHRMbUV2US1sVWR0VHpHT0dKZlpxSnlQMUc1VVlXZ25DZWp0ckdHeHhZT21aTkhVZEZMYnZXc2xpVGZwNmM5TS0tVWxsZXljWkRyT284NE1vN0RORTFiSVdSQUZkbl9JZ09DM2hhQVh2ejJsdTRadlVRZWZlcG5nVGVyd3oxR01iMnBZRkpCaUZDNy1HOGxBbzJJNlBibTRfR1c4UkJ3?oc=5 |
| news | Runner's World | market_data_or_odds | 2026-06-18T07:00:00Z | The 2027 London Marathon will be a two-day event – here are your odds of getting a ballot place - Runner's World | https://news.google.com/rss/articles/CBMikAFBVV95cUxPdkltUHNuWkxHTUFDenFrWmpQTmJ0S3E0Z090N3I5dDZfTEFiVnQ2aGdRUmFscTFJcjVSc0s4NlF5clp5UXhOZ1F0M3pHX2ZzS2RxOUpNT1ZYOUNCcU91eHc3WjVITy1oV25sT2RoVTBwYzdYdC1SWEpyc3M2Tnh4T3VCdVpGUzVjanZZVkY1ano?oc=5 |
| news | Legit.ng | aggregator | 2026-06-08T07:00:00Z | 2027 election: Cleric shares prophecy on Tinubu’s possible loss to Atiku - Legit.ng | https://news.google.com/rss/articles/CBMipgFBVV95cUxNYnh6REZyWUhTSV9kczM0eTR4TXpCV2tFUXBfWl9ONlp6RzRZdmwzNjdBTlY3dUZ6Mmt3S3NBRHJPRm1aYm1fYll3dWZvcVZTbm4wZWtvLU91d1pqcWtyRlRwX2pqREMySjlCeGNvUi1zVF8xNjIzX0l2X3BucTdPT2tHTnEzMnp5U2RMZFhRektleC03djB6RjFIdXNkVm1lY0l3YTlB?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0001`
- Confidence: `0.6000`
- Edge: `-0.0184`
- Reasoning: There is no credible, high-quality evidence that Jesus Christ has returned, and the event window remains open until before 2027. The fundamental probability is effectively negligible, but the NO price is already 0.9815, leaving only about 1.8 percentage points of theoretical edge even under an extremely low YES estimate. This is far below the required 8-point edge for a conservative buy_no trade, so capital preservation favors no_trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.0001,
  "market_probability": 0.0185,
  "edge": 0.0184,
  "confidence": 0.6,
  "reasoning": "There is no credible, high-quality evidence that Jesus Christ has returned, and the event window remains open until before 2027. The fundamental probability is effectively negligible, but the NO price is already 0.9815, leaving only about 1.8 percentage points of theoretical edge even under an extremely low YES estimate. This is far below the required 8-point edge for a conservative buy_no trade, so capital preservation favors no_trade.",
  "timeline_summary": "As of 2026-07-02, the deadline has not passed. Relevant 2026 articles are mostly pre-deadline coverage of prediction-market activity, viral trading, or prior-year non-resolution, not post-event factual evidence. No newest decisive source establishes a YES outcome.",
  "source_quality": "weak",
  "confidence_cap_reason": "Relevant evidence is mostly aggregator, opinion, or market-coverage articles rather than official or decisive sources; confidence capped at 0.60.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Will Jesus return this year? Prediction market resets wager for 2026 - NewsNation",
      "url": "https://news.google.com/rss/articles/CBMihAFBVV95cUxOWmtkcThNRG1SYXk2UUktR2FyM1ZJVDAwVWlLa05OSnBaVVAtM09rUWkwQmUteWlZczk2Y1IwaXhZNkQ0ZDVnQ0NQMjRIQnJaUHduNFdncUJiRUR5U09pdjVrdHVWX1JPTEkyS2F0UlZJZ0tSYldlajI2TWNqYzBjaDNWdV_SAYoBQVVfeXFMTUI5WUZjeVJISC1LUXdoWnlRU2pwbVZaanZKZHloUVU1MmpTTFNfRkhqZWh5Y2FZdVB1Ql9jWGs4RUFqbk1iazI1M09yNDI4LWFIMzZvVFE0Wkc2clB3ZnJFbWpWeVVnYUZyZ3NGNENnV0pSV3RBd3JDSDAxWFRxWHprSV9peFItRVVB?oc=5",
      "summary": "Reports that the prediction market reset for 2026 after the prior year; this is market-context coverage, not evidence of the event occurring."
    },
    {
      "source": "news",
      "title": "Bets Against Jesus Christ’s Return in 2025 Pay Out Big On Prediction Markets - 2oceansvibe News",
      "url": "https://new...
```

## 24. Will Oprah Winfrey win the 2028 Democratic presidential nomination?

- Top market ID: `559687`
- Condition ID: `0xe06a7e94cf2fa8dc2085b7610fe16e9be1cde6654f34d365c13da1149b276c61`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `61542 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/5e5bb976-63a4-4b6b-9d70-6c8bbcfda9c6.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559687`
- Selected condition: `0xe06a7e94cf2fa8dc2085b7610fe16e9be1cde6654f34d365c13da1149b276c61`
- Selected question: Will Oprah Winfrey win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Oprah Winfrey, 2028 Democratic presidential nomination, 2028 Democratic primaries, Democratic Party nominee 2028, Oprah 2028 presidential run`
- Queries:
  - Oprah Winfrey 2028 Democratic presidential nomination
  - Oprah Winfrey 2028 presidential run Democratic primary
  - 2028 Democratic presidential nominee Oprah Winfrey
  - Oprah Winfrey odds 2028 Democratic nomination
  - 2028 Democratic primary candidates Oprah Winfrey

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Oprah Winfrey 2028 Democratic presidential nomination | 10 | 18 | news:ok(15), reddit:ok(4) |
| Oprah Winfrey 2028 presidential run Democratic primary | 10 | 15 | news:ok(15), reddit:ok(0) |
| 2028 Democratic presidential nominee Oprah Winfrey | 10 | 17 | news:ok(15), reddit:ok(3) |
| Oprah Winfrey odds 2028 Democratic nomination | 10 | 16 | news:ok(15), reddit:ok(1) |

### Evidence Quality
- Results: `40` total, `40` dated, `2` fresh within 7d, `6` recent within 30d, `8` older than 365d, `0` missing dates
- Time range: `2024-11-06T08:00:00+00:00` to `2026-06-27T05:39:00+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=4, market_data_or_odds=13, aggregator=23`
- Top publishers: `facebook.com=5, New York Magazine=4, The Coloradoan=4, The Hill=4, The Spokesman-Review=4, DeFi Rate=3, NBC News=3, Zeteo \| Substack=3`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | CryptoSlate | market_data_or_odds | 2026-06-27T05:39:00Z | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| news | CryptoSlate | market_data_or_odds | 2026-06-27T05:39:00Z | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| news | NBC News | wire_or_major | 2026-06-24T00:13:00Z | Maryland Gov. Wes Moore starts down path to re-election as 2028 looms in the future - NBC News | https://news.google.com/rss/articles/CBMisAFBVV95cUxNMkRtVnZ3MDNtOFN0OWZTUkpyRHR1UmtfOHlveTFPTFB4NWhCRlVxMEg0cTJBbTJZajdpUml5TVd2V1JQcktMbWxPQThmc2d5RFNPbC1OeU9iLWlEU0VMRGxFbW5NOHc2N1BDN2g0czV1TGtISHJaSi1MZWlyOE9YQU5xMmxmSGtycmlEUWlZWDQ2cVIzOThKdWtDcThwR0prRFN4M0dIcWVuV0t2RjRhdA?oc=5 |
| news | NBC News | wire_or_major | 2026-06-24T00:13:00Z | Maryland Gov. Wes Moore starts down path to re-election as 2028 looms in the future - NBC News | https://news.google.com/rss/articles/CBMisAFBVV95cUxNMkRtVnZ3MDNtOFN0OWZTUkpyRHR1UmtfOHlveTFPTFB4NWhCRlVxMEg0cTJBbTJZajdpUml5TVd2V1JQcktMbWxPQThmc2d5RFNPbC1OeU9iLWlEU0VMRGxFbW5NOHc2N1BDN2g0czV1TGtISHJaSi1MZWlyOE9YQU5xMmxmSGtycmlEUWlZWDQ2cVIzOThKdWtDcThwR0prRFN4M0dIcWVuV0t2RjRhdA?oc=5 |
| news | NBC News | wire_or_major | 2026-06-24T00:13:00Z | Maryland Gov. Wes Moore starts down path to re-election as 2028 looms in the future - NBC News | https://news.google.com/rss/articles/CBMisAFBVV95cUxNMkRtVnZ3MDNtOFN0OWZTUkpyRHR1UmtfOHlveTFPTFB4NWhCRlVxMEg0cTJBbTJZajdpUml5TVd2V1JQcktMbWxPQThmc2d5RFNPbC1OeU9iLWlEU0VMRGxFbW5NOHc2N1BDN2g0czV1TGtISHJaSi1MZWlyOE9YQU5xMmxmSGtycmlEUWlZWDQ2cVIzOThKdWtDcThwR0prRFN4M0dIcWVuV0t2RjRhdA?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0020`
- Confidence: `0.5500`
- Edge: `-0.0055`
- Reasoning: Oprah Winfrey has no apparent campaign activity or credible current reporting indicating she is pursuing the 2028 Democratic nomination. However, the market is already priced extremely low at 0.75% YES, and the maximum practical NO edge is only about 0.55 percentage points using a very low probability estimate. That is far below the required conservative trading threshold, and the evidence base is mostly speculative/secondary rather than decisive.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.002,
  "market_probability": 0.0075,
  "edge": 0.0055,
  "confidence": 0.55,
  "reasoning": "Oprah Winfrey has no apparent campaign activity or credible current reporting indicating she is pursuing the 2028 Democratic nomination. However, the market is already priced extremely low at 0.75% YES, and the maximum practical NO edge is only about 0.55 percentage points using a very low probability estimate. That is far below the required conservative trading threshold, and the evidence base is mostly speculative/secondary rather than decisive.",
  "timeline_summary": "Newest evidence is pre-event speculation and odds/contender coverage from June 2026. It discusses the open 2028 Democratic field and other potential contenders, but provides no decisive post-event fact or current high-quality evidence that Oprah is running or gaining nomination support.",
  "source_quality": "weak",
  "confidence_cap_reason": "Mostly aggregator, odds, and speculative contender articles; no official or high-quality Oprah-specific evidence.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Maryland Gov. Wes Moore starts down path to re-election as 2028 looms in the future - NBC News",
      "url": "https://news.google.com/rss/articles/CBMisAFBVV95cUxNMkRtVnZ3MDNtOFN0OWZTUkpyRHR1UmtfOHlveTFPTFB4NWhCRlVxMEg0cTJBbTJZajdpUml5TVd2V1JQcktMbWxPQThmc2d5RFNPbC1OeU9iLWlEU0VMRGxFbW5NOHc2N1BDN2g0czV1TGtISHJaSi1MZWlyOE9YQU5xMmxmSGtycmlEUWlZWDQ2cVIzOThKdWtDcThwR0prRFN4M0dIcWVuV0t2RjRhdA?oc=5",
      "summary": "Major-source coverage focuses on conventional Democratic figures such as Wes Moore in the 2028 context, not Oprah Winfrey."
    },
    {
      "source": "news",
      "title": "Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate",
      "url": "https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4...
```

## 40. Strait of Hormuz traffic returns to normal by end of June?

- Top market ID: `1971905`
- Condition ID: `0x348cd9adf4f6855f58bd9c6dbf9ff251c4142ef77233a5dc95c65b4b61cd2187`
- YES/NO price: `0.0025` / `0.9975`
- Duration: `82950 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/406661c2-4958-4270-8abb-39f483834207.json`

### Market Selection
- Selected ID: `1971905`
- Selected condition: `0x348cd9adf4f6855f58bd9c6dbf9ff251c4142ef77233a5dc95c65b4b61cd2187`
- Selected question: Strait of Hormuz traffic returns to normal by end of June?
- Matches top market: `true`

### Search Plan
- Keywords: `Strait of Hormuz, traffic returns to normal, shipping traffic, oil tanker traffic, end of June`
- Queries:
  - Strait of Hormuz traffic returns to normal end of June
  - Strait of Hormuz shipping traffic June normal levels
  - Strait of Hormuz tanker traffic disruption June
  - Strait of Hormuz vessel traffic latest June
  - Strait of Hormuz oil shipping traffic normal by June 30

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Strait of Hormuz traffic returns to normal end of June | 10 | 15 | news:ok(15), reddit:ok(0) |
| Strait of Hormuz shipping traffic June normal levels | 10 | 15 | news:ok(15), reddit:ok(0) |
| Strait of Hormuz tanker traffic disruption June | 10 | 15 | news:ok(15), reddit:ok(0) |
| Strait of Hormuz vessel traffic latest June | 10 | 19 | news:ok(15), reddit:ok(4) |

### Evidence Quality
- Results: `40` total, `40` dated, `26` fresh within 7d, `39` recent within 30d, `0` older than 365d, `0` missing dates
- Time range: `2026-05-04T07:00:00+00:00` to `2026-07-01T10:06:00+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=19, aggregator=21`
- Top publishers: `Reuters=5, CNBC=4, Crypto Briefing=4, CBS News=2, NBC News=2, The Conversation=2, The Washington Post=2, ABC News & Headlines – Australian Broadcasting Corporation=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | CBS News | wire_or_major | 2026-06-29T22:32:00Z | Ship traffic drops in Strait of Hormuz after weekend attacks - CBS News | https://news.google.com/rss/articles/CBMilgFBVV95cUxQYVpHWW1heTY4NkJsU1N4X1otVG5URTlKSUVTZHJIMlBkRnBCaEl0SmZRWGhLZW9sQV8wWXVDbk9IZE9fR1NlN1d1TWNyV2F2cmkzcWRpM2hJNF9hd1pfY2ExSzd0ZUVULUpGQm1INVVMc2RKVzRNcFZyazY0SXl4N2NnQkNCSkV3NFdzM19FbnJvNFpBVEE?oc=5 |
| news | Reuters | wire_or_major | 2026-07-01T10:06:00Z | US, Iran talks conclude in Doha, focused on Strait of Hormuz - Reuters | https://news.google.com/rss/articles/CBMiuwFBVV95cUxNR2I3cUEydmhlWVB5bmFRM1JuTXZVRHdDVFV6MTFjWHc0V3NFeDBCNFR0ZEJ0U2NjR213NWJwYlQwb0pNQjZmbU1tdlJjRlF2ZUZKZjBBRmpteTM1SUthZV9ESXZpaVRvSVhUaUYxb1lFenoxLUU2MklQd0I1OC1XR1NGSVo4b29CdVZ5ZzQ0QXp4MFdlMnoyRS1Rak0tTVNvYVU1RVhtb29hdENLeldfakJsMHNNaWNkQ0Uw?oc=5 |
| news | ABC News & Headlines – Australian Broadcasting Corporation | wire_or_major | 2026-06-29T20:13:03Z | Strait of Hormuz strikes likely to disrupt shipping again - ABC News & Headlines – Australian Broadcasting Corporation | https://news.google.com/rss/articles/CBMipgFBVV95cUxPd09yUVdNcGpMdk5mS0Jhejd0MnplMGJIMndsMGNaTUZ3UjNJeVRvemJvX2t0bXppVTBKVEVtMHBwY3BNWi1LT0EzUGlZelNGUDd0bnJmdmZGWlk1YXdlTmlBX1pDU3JBRDVCV3NoZnlQVW45eTdweUpGOEx1Z0tSTjRzaEdYckVhNV9UY1AyaTZaMmR3VDNyczRTUkRqZjJlLWxVaFpR?oc=5 |
| news | Reuters | wire_or_major | 2026-06-26T11:02:09Z | Traffic through Strait of Hormuz slows after attack on ship - Reuters | https://news.google.com/rss/articles/CBMiqAFBVV95cUxNb0RZUWV0dlNESm5UZ2xLNEllSE5oVGFhTkMwWVNTRlpDOXpzLWhrX3R1QXhwNWtmLUNUdEdySEVmUFgzc0xPdUJtY3VlejVUUGhKMTlZQTF6dlg5LXdCR1BMS3dETGdzcko4VUlzb0poczNXN1FvaHZoWC1FR25NZzFjWUEwaE5xUzg3bU1Wb1VGU3d2QVBzX0QxUWtlbmxzMEdiejZGRko?oc=5 |
| news | NPR | wire_or_major | 2026-06-26T05:36:59Z | UN agency pauses evacuation of ships through the Strait of Hormuz after attack on vessel - NPR | https://news.google.com/rss/articles/CBMixAFBVV95cUxOYlZfd25fOFJFWjJTdTNRZkw5VG12ZElBVGx6M1JYR2hmSFNKckxuc1E1UG1ReE5odTRtWjlOQzJtalJmRktrbUQxbklXTllBV1pFVHRNdEc5OE94TXVuaFEwaDJjRTZHSFE2cHRHa2N3OW5TZjdVS2pjYUVlbFVhMTQ2cFJrdURzOGk3ZmcwMjhzZDdSU2xLcDdwcE1wQkU4LUhJdUQwbTNLeElwUkpCYWdxME1yeThSNFhINWpZajJ4NTQt?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0100`
- Confidence: `0.8000`
- Edge: `0.0075`
- Reasoning: The end-of-June deadline has passed, and the best timely evidence indicates traffic had not returned to normal by then: major sources reported renewed drops after attacks, and even recovery-oriented reports described Hormuz as only partially recovered or far from normal. That strongly favors NO, but the NO price is already 0.9975, leaving no conservative entry edge. Buying YES also lacks sufficient edge and is contrary to the evidence.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.01,
  "market_probability": 0.0025,
  "edge": 0.0075,
  "confidence": 0.8,
  "reasoning": "The end-of-June deadline has passed, and the best timely evidence indicates traffic had not returned to normal by then: major sources reported renewed drops after attacks, and even recovery-oriented reports described Hormuz as only partially recovered or far from normal. That strongly favors NO, but the NO price is already 0.9975, leaving no conservative entry edge. Buying YES also lacks sufficient edge and is contrary to the evidence.",
  "timeline_summary": "Post-event evidence around June 29-30 is most relevant. CBS and other major sources reported traffic drops after weekend attacks on June 29; Reuters on June 30 described Hormuz as 'half-open' with recovery hopes, not normal; secondary reports noting traffic rising still described it as below normal. Reuters on July 1 reports talks after the deadline, not evidence of normal traffic by end-June.",
  "source_quality": "strong",
  "confidence_cap_reason": "No official traffic dataset or market resolution notice provided; some secondary reports mention recovery, though they do not establish normal traffic by the deadline.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Ship traffic drops in Strait of Hormuz after weekend attacks - CBS News",
      "url": "https://news.google.com/rss/articles/CBMilgFBVV95cUxQYVpHWW1heTY4NkJsU1N4X1otVG5URTlKSUVTZHJIMlBkRnBCaEl0SmZRWGhLZW9sQV8wWXVDbk9IZE9fR1NlN1d1TWNyV2F2cmkzcWRpM2hJNF9hd1pfY2ExSzd0ZUVULUpGQm1INVVMc2RKVzRNcFZyazY0SXl4N2NnQkNCSkV3NFdzM19FbnJvNFpBVEE?oc=5",
      "summary": "Major-source post-event report on June 29 says ship traffic dropped after weekend attacks, arguing against a normal return by end-June."
    },
    {
      "source": "news",
      "title": "Hormuz half-open: tanker fleet prices in recovery hope - Reuters",
      "url": "https://news.google.com/rss/articles/CBMiuwFBVV95cUxPZzJHSWZ3UnlJbEcxW...
```

## 52. Will the US confirm that aliens exist before 2027?

- Top market ID: `703257`
- Condition ID: `0x747dc809fb79e1b05be09c42d6179459a58de2ef3e40f02484a4e1260f741f75`
- YES/NO price: `0.0650` / `0.9350`
- Duration: `70091 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/7c9a7f76-d982-4878-b3ff-1342066415b5.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `703257`
- Selected condition: `0x747dc809fb79e1b05be09c42d6179459a58de2ef3e40f02484a4e1260f741f75`
- Selected question: Will the US confirm that aliens exist before 2027?
- Matches top market: `true`

### Search Plan
- Keywords: `US government, alien existence, extraterrestrial life, UFO disclosure, UAP disclosure, confirmation before 2027`
- Queries:
  - US government confirms aliens exist before 2027
  - UAP disclosure official confirmation extraterrestrial life
  - White House Pentagon alien existence confirmation
  - US Congress UFO UAP disclosure aliens
  - prediction market aliens exist before 2027

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| US government confirms aliens exist before 2027 | 10 | 20 | news:ok(15), reddit:ok(7) |
| UAP disclosure official confirmation extraterrestrial life | 10 | 29 | news:ok(15), reddit:ok(20) |
| White House Pentagon alien existence confirmation | 10 | 28 | news:ok(15), reddit:ok(17) |
| US Congress UFO UAP disclosure aliens | 10 | 25 | news:ok(15), reddit:ok(20) |

### Evidence Quality
- Results: `40` total, `40` dated, `7` fresh within 7d, `13` recent within 30d, `13` older than 365d, `0` missing dates
- Time range: `2018-01-29T13:45:56+00:00` to `2026-07-01T21:04:30+00:00`
- Best source tier: `official`
- Source tiers: `official=3, wire_or_major=2, market_data_or_odds=6, aggregator=16, social=13`
- Top publishers: `reddit.com=13, DeFi Rate=3, NewsNation=3, ABC7 Chicago=1, Bitget=1, CBS News=1, Coinbase=1, CryptoSlate=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | Kavout \| AI | official | 2026-07-01T21:04:30Z | Is the U.S. Government Signaling a New Era of Disclosure with Aliens.gov - Kavout \| AI | https://news.google.com/rss/articles/CBMiqgFBVV95cUxPZ2ljcG44bjNCTkJoaDVnd0hKVFl6MHJLVXQxVk1SdHBCNnFmSi1MLXU5OFlnRUV3TGhOamFoQVRzb2tvZDRhWXlscGctZ1VtOWJqRjk3MnkwLU9wV1ZnZ1RRc3I0S3VDRVhOc29WMG9IU1p5RmROb1BxcDJoVWFtSThpMDdjQ2h4dXFRb2hSOXVveUZTdmthTUJCWTdheHZJUl90eXhQWDRoUQ?oc=5 |
| news | DeFi Rate | market_data_or_odds | 2026-07-01T13:46:15Z | Live Odds on the US Confirming Aliens Exist Before 2027 - DeFi Rate | https://news.google.com/rss/articles/CBMiakFVX3lxTE5CNUJpazRmS1BkQ2tsb0dENHhYV09nYloyUTRGOEhkUm9pVVFGTkdzX0RLS3hnYjBSTUh4OF92LWd0LUZ3OTlqQnpyVE1SSkZhaWRSQVNPNGZBOGVuQVU2NzFXQ2Q1SVFkSWc?oc=5 |
| news | DeFi Rate | market_data_or_odds | 2026-07-01T13:46:15Z | Live Odds on the US Confirming Aliens Exist Before 2027 - DeFi Rate | https://news.google.com/rss/articles/CBMiakFVX3lxTE5CNUJpazRmS1BkQ2tsb0dENHhYV09nYloyUTRGOEhkUm9pVVFGTkdzX0RLS3hnYjBSTUh4OF92LWd0LUZ3OTlqQnpyVE1SSkZhaWRSQVNPNGZBOGVuQVU2NzFXQ2Q1SVFkSWc?oc=5 |
| news | DeFi Rate | market_data_or_odds | 2026-07-01T13:46:15Z | Live Odds on the US Confirming Aliens Exist Before 2027 - DeFi Rate | https://news.google.com/rss/articles/CBMiakFVX3lxTE5CNUJpazRmS1BkQ2tsb0dENHhYV09nYloyUTRGOEhkUm9pVVFGTkdzX0RLS3hnYjBSTUh4OF92LWd0LUZ3OTlqQnpyVE1SSkZhaWRSQVNPNGZBOGVuQVU2NzFXQ2Q1SVFkSWc?oc=5 |
| news | NewsNation | aggregator | 2026-06-26T00:18:02Z | UFO transparency at the heart of Disclosure Forum - NewsNation | https://news.google.com/rss/articles/CBMihgFBVV95cUxQejVLNGd6TFFnNTl3b09mNUU3YkdnYzY5TTE4dHQ3SDJhbHExTUFLdUVTckt2Nlk0Q19CR0VIY3lZR3JYajdDTGFDY1E2b3pfeVlBTXVRS3dISmFlWlBRazBJaFVsU0xtb1pvS2hsTXhPajhUUDdjb1pjcC1uRUZsMjNOTllGUdIBiwFBVV95cUxNYnBuWVNwQ05rYm56ajU0OHl1VVNPQXZmazVwci13S0E1ZUxfekdUblN2bWxJZXM4TEt1R3R4d3lpSHFLUm1jUFBCZWNFYjhOYUN3Q2hZNlFkbEtFTHAwbnBvWEZmMlktWTd6N29IeEZxTXFodURoYTRIWEYwY19FaExGdjNHQWZESnBn?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0450`
- Confidence: `0.5800`
- Edge: `-0.0200`
- Reasoning: The evidence shows continued UAP/UFO disclosure activity, political pressure, and release of declassified files, but no reliable source indicates that the U.S. has confirmed extraterrestrial life. The strongest sources describe file releases and transparency efforts, not confirmation that aliens exist. The YES price at 6.5% is somewhat above my estimate, but the NO edge is only about 2 points, far below the 8-point conservative-trading threshold. Capital preservation favors no trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.045,
  "market_probability": 0.065,
  "edge": 0.02,
  "confidence": 0.58,
  "reasoning": "The evidence shows continued UAP/UFO disclosure activity, political pressure, and release of declassified files, but no reliable source indicates that the U.S. has confirmed extraterrestrial life. The strongest sources describe file releases and transparency efforts, not confirmation that aliens exist. The YES price at 6.5% is somewhat above my estimate, but the NO edge is only about 2 points, far below the 8-point conservative-trading threshold. Capital preservation favors no trade.",
  "timeline_summary": "Feb 2026: Trump reportedly directed the Pentagon to release UFO/alien-related files, a pre-event disclosure signal. Mar 2026: Aliens.gov domain registration sparked speculation, not confirmation. May 2026: NBC reported Pentagon release of declassified UFO files, a post-release fact but not alien confirmation. Late Jun-Jul 2026: disclosure forums, whistleblower claims, and odds/speculation articles continue, but none are decisive post-event confirmation.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Mostly aggregator/speculative disclosure coverage; strongest major sources support file-release activity but not the market-resolving claim.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Trump says he's directing Pentagon to release any files on UFOs and \"alien and extraterrestrial life\"",
      "url": "https://news.google.com/rss/articles/CBMijwFBVV95cUxNRWxsODRpWE1kYzV6OXY5RWdzdVk5el9BOHZvZlBPMENnVjFjWFo0MTdUUG9xTVVvTjJqU3RLZ1B5ZnZXR2ZUcUdrblJUSWJSRVN2TWdoQjBMd3lTU1RmLV9SX3lYcmJZbkduLURtcFZrWHViRUJrYmRmUkJjNkxfdmZkdWhKc0lDeG9OMVdEQdIBlAFBVV95cUxQeHhzS2l3dU9MTlZmSDRWTWFkTWx1b3o0UE1ha21kakVnMUVyS2hFUG9HQWxvZ2d4OWlwdVVrZ1FSc3FJMmktMjN2d29hRFFjUDctNHFFOWpqZVRxQURKd2VWTC1WZ1VlQUdDalRuYjVfNzRZcW1fRmswWUtvc2p5R284enBGYm4tQy1Gd051cVNuemRD?oc=5",
      "summary": "Major-source report that the admini...
```

## 55. Will Trump acquire Greenland before 2027?

- Top market ID: `997488`
- Condition ID: `0xd595eb9b81885ff018738300c79047e3ec89e87294424f57a29a7fa9162bf116`
- YES/NO price: `0.0535` / `0.9465`
- Duration: `77704 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/04c32dbf-230d-4c2a-b354-8a15c3ff9761.json`

### Market Selection
- Selected ID: `997488`
- Selected condition: `0xd595eb9b81885ff018738300c79047e3ec89e87294424f57a29a7fa9162bf116`
- Selected question: Will Trump acquire Greenland before 2027?
- Matches top market: `true`

### Search Plan
- Keywords: `Trump, Greenland, acquire Greenland, U.S. purchase of Greenland, before 2027, Trump Greenland deal`
- Queries:
  - Trump acquire Greenland before 2027
  - Trump Greenland purchase proposal
  - U.S. purchase of Greenland Trump
  - Greenland acquisition by United States 2027
  - Trump Greenland deal latest news

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Trump acquire Greenland before 2027 | 10 | 26 | news:ok(25), reddit:ok(4) |
| Trump Greenland purchase proposal | 10 | 32 | news:ok(15), reddit:ok(20) |
| U.S. purchase of Greenland Trump | 10 | 31 | news:ok(15), reddit:ok(20) |
| Greenland acquisition by United States 2027 | 10 | 19 | news:ok(15), reddit:ok(4) |

### Evidence Quality
- Results: `40` total, `40` dated, `2` fresh within 7d, `10` recent within 30d, `9` older than 365d, `0` missing dates
- Time range: `2025-02-16T14:34:25+00:00` to `2026-06-29T01:31:00+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=5, market_data_or_odds=9, aggregator=15, social=9, unknown_or_secondary=2`
- Top publishers: `reddit.com=9, StartupHub.ai=3, BBC=2, Columbia Undergraduate Law Review=2, Fox Business=2, Kalshi News=2, Newsweek=2, PBS=2`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | Yahoo Finance | aggregator | 2026-06-29T01:31:00Z | Trump To Secure Control Of Greenland In 2026? Nah, Say Crypto Punters As Rhetoric Cools Significantly Since January - Ya... | https://news.google.com/rss/articles/CBMiogFBVV95cUxNUE0tYmtfRXpkaGZhS0FndUNxLWQyNUREeUJka0ZUTWJ6N2Z5ZW15bk1sOE1IZkxmNzVJQ0Z0azRhbFVVNk1rbHZYcWVQUGc2MVBOWnJtaXpxeU9ITXg3WWdjN1lzdEpmZzEybkU4bGo5OXhjLWlPQ2hhWTNSVkJycXYwaXdYMDFObWxwTVE3MDRlWjhjSktsdzBiSXlscGxtLUE?oc=5 |
| news | 時事論壇 | unknown_or_secondary | 2026-06-28T09:15:00Z | 國際現勢 -- 開欄文 - 時事論壇 | https://city.udn.com/2976/7291863?raid=7296706 |
| news | Reuters | wire_or_major | 2026-06-03T07:00:00Z | Rubio: Greenland talks continue, 'in a good place' - Reuters | https://news.google.com/rss/articles/CBMijwFBVV95cUxOVGlGTF9PQzltS3ZYLWxQbzg4RkVBaHBsY0hWQ19qY0tMVVItWmg5ZlBIck8yd1pRa1RjbVhIUnplTzF5TkFOUXBZdjBWZzJaNkQ5Q1ladGt0NzYwZV82ZFlsTFFrTVk2akpPSHBYQjh5bzRCWGJSUWo4ZGZMbENrMU1zclVKdnMyYWpFWjBvNA?oc=5 |
| news | StartupHub.ai | market_data_or_odds | 2026-06-11T07:00:00Z | US Greenland Acquisition Odds Shift - StartupHub.ai | https://news.google.com/rss/articles/CBMimAFBVV95cUxOZmtJa21EclFwa0dtTTJyZXF4d0tvMnVYSDlaSThWT09veUdHT0Y0Q1VPN1lsSzBzX0JPQUVUZ2pvd29RUHhPSGF5eGRIMmJLaGxGRVNKUlpsN25hWWY1cHY1akFxUDJ1d3owZmVZRnRpTVBYaUxUbEZjcmhibFQwNk9Ob0NoZVdPU1RCVnlRblFnUFE4UzJNcw?oc=5 |
| news | Benzinga | aggregator | 2026-06-24T04:08:24Z | Trump To Secure Control Of Greenland In 2026? Nah, Say Crypto Punters As Rhetoric Cools Significantly Sin - Benzinga | https://news.google.com/rss/articles/CBMi8AFBVV95cUxQQ0FOaGE1VExfZzhxNUNWQURaV25RaC11dkU4MjBOZDA0VFlkbnRZTnVURi1KS0JzSzAydjhWWEp3Q1kzMlMteC1Pc0dyNnp3R0NydldEWEx3YmVKeGt3SGhkNkVfTERHMGl6T2gwUFlXMlNXUnBEVzhNLXJIcmRRQkZuLWpuSjJ2amhDOG1iMWNiYU1MMFZCSy04Wk1OS3M0MnNWZlJWVGdsNFlweURDQS1QOF9TV2ZGN3EyUU9Ua2ctcTdiZE5XWDFSMURobHJqWF9nRVFhSExWTFB2aDBmTDc1d2hBRWVuemNnelk2bFU?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0250`
- Confidence: `0.7200`
- Edge: `-0.0285`
- Reasoning: The chance of a completed U.S. acquisition of Greenland before 2027 appears very low given the short remaining timeline, likely need for Danish/Greenlandic political consent, legal and diplomatic complexity, and recent reports that rhetoric has cooled. However, the NO price already implies a very high probability, leaving only about 3.35 percentage points of estimated edge, well below the conservative 8-point threshold. The evidence supports a low YES probability but not a capital-preservation trade at this price.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.025,
  "market_probability": 0.0535,
  "edge": 0.0335,
  "confidence": 0.72,
  "reasoning": "The chance of a completed U.S. acquisition of Greenland before 2027 appears very low given the short remaining timeline, likely need for Danish/Greenlandic political consent, legal and diplomatic complexity, and recent reports that rhetoric has cooled. However, the NO price already implies a very high probability, leaving only about 3.35 percentage points of estimated edge, well below the conservative 8-point threshold. The evidence supports a low YES probability but not a capital-preservation trade at this price.",
  "timeline_summary": "Newest items in late June 2026 are mostly aggregator/market-commentary reports saying prediction-market bettors see reduced odds as rhetoric cooled. The strongest recent primary-style source is Reuters on 2026-06-03 saying Greenland talks continue and are 'in a good place,' which is pre-event and does not establish an acquisition. No post-event evidence shows an acquisition has occurred.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Newest evidence is not decisive and includes aggregators/market commentary; strongest wire evidence confirms talks but not a binding acquisition.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Trump To Secure Control Of Greenland In 2026? Nah, Say Crypto Punters As Rhetoric Cools Significantly Since January - Yahoo Finance",
      "url": "https://news.google.com/rss/articles/CBMiogFBVV95cUxNUE0tYmtfRXpkaGZhS0FndUNxLWQyNUREeUJka0ZUTWJ6N2Z5ZW15bk1sOE1IZkxmNzVJQ0Z0azRhbFVVNk1rbHZYcWVQUGc2MVBOWnJtaXpxeU9ITXg3WWdjN1lzdEpmZzEybkU4bGo5OXhjLWlPQ2hhWTNSVkJycXYwaXdYMDFObWxwTVE3MDRlWjhjSktsdzBiSXlscGxtLUE?oc=5",
      "summary": "Recent market-focused report says expectations have cooled significantly since January, supporting a lower YES probability."
    },
    {
      "source": "news",
      "title": "Trump rules out using military for...
```

## 77. Will Elon Musk win the 2028 US Presidential Election?

- Top market ID: `561250`
- Condition ID: `0x68e3c4e0dd8f82d010060032006fd157401b0bd8e04bd2953ae293e31eb99bf6`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `73766 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/0dd7de28-ed0a-4241-9235-de94e159e943.json`
- Flags: `no_fresh_evidence`

### Market Selection
- Selected ID: `561250`
- Selected condition: `0x68e3c4e0dd8f82d010060032006fd157401b0bd8e04bd2953ae293e31eb99bf6`
- Selected question: Will Elon Musk win the 2028 US Presidential Election?
- Matches top market: `true`

### Search Plan
- Keywords: `Elon Musk, 2028 US presidential election, US presidency eligibility, 2028 Republican nomination, 2028 presidential candidates`
- Queries:
  - Elon Musk 2028 US presidential election
  - Elon Musk presidential eligibility natural born citizen
  - 2028 US presidential election candidates Elon Musk
  - Elon Musk 2028 Republican nomination
  - prediction market Elon Musk 2028 president

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Elon Musk 2028 US presidential election | 10 | 34 | news:ok(15), reddit:ok(20) |
| Elon Musk presidential eligibility natural born citizen | 10 | 15 | news:ok(15), reddit:ok(0) |
| 2028 US presidential election candidates Elon Musk | 10 | 33 | news:ok(15), reddit:ok(20) |
| Elon Musk 2028 Republican nomination | 10 | 27 | news:ok(15), reddit:ok(12) |

### Evidence Quality
- Results: `40` total, `40` dated, `0` fresh within 7d, `2` recent within 30d, `19` older than 365d, `0` missing dates
- Time range: `2020-08-03T03:36:50+00:00` to `2026-06-19T07:00:00+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=3, market_data_or_odds=6, aggregator=20, social=11`
- Top publishers: `reddit.com=11, Newsweek=3, CleanTechnica=2, DeFi Rate=2, The Independent=2, The Times of India=2, Visual Capitalist=2, Axios=1`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | Covers.com | aggregator | 2026-06-17T07:00:00Z | 2028 Republican Presidential Nominee: J.D. Vance Increases Lead on the Prediction Markets - Covers.com | https://news.google.com/rss/articles/CBMikAFBVV95cUxQUkVJS0JtWE5zdGVsMlBsc3g0ckpMSk5MTUwwSXlIaEFaLXh2Y1RHRF9XeEFSWUhHUGxmMkV6Tnhnc1VUNTdONE9mRXhsUS1rZGVIdWpTb1J0VE1IWE5kcUJOYUpWVEpkS0J3RUtuc1h5UGZWVklUQVl5a1BoT01TY3pfY2NybTVCZ3loRnJWcFY?oc=5 |
| news | Forbes | aggregator | 2026-06-19T07:00:00Z | Iran War Spotlights Rubio Vs. Vance 2028 Battle—Who Will Billionaires Support? - Forbes | https://news.google.com/rss/articles/CBMipgFBVV95cUxOazRsSDE4bHJobzVteE9WNGRWWjJTMDJZLXNpaUw5OXRrbnFLYnZQYzlBa0U3NG5aM3NJRnIwMjE0SVBCMG92ZUNsRTV0bkxublpNeGw2d2RMbVpSbEdyenVfSV9sLXBsMnNIZ3lfTnJkSzRjd0ltWVo4YXRIRlY2S0RlY3dUZzg5bkMxOG9GOTJyejdkMkNFVU1OZTNhNm80cWZDOExn?oc=5 |
| news | Breaking News, Latest News and Videos | wire_or_major | 2025-10-08T07:00:00Z | How a Pennsylvania Supreme Court election could influence the 2028 presidential race - ABC News - Breaking News, Latest ... | https://news.google.com/rss/articles/CBMitwFBVV95cUxNLV9VbG1DdGxkRWtMaFFVWHJIM3p1OHN3eGpwLVM2cWp0Z0pLQ1hMamdpNzhJVGNrZHF3UkRwSnUxRExoRkJkQVY5OXdUUEFhMHk0Z19PRFVSdEhEWFBvRUZVTmxUNnJ1d3N6TEg5bllVdjBKM2NRQmlHTHNyN2lybWVLNU9lRGdlVmp2QUdhS0JKdHhTajE3ZUpSeUpkdVo0YjJiVWQtcm83a0lxQTFYeXlEMVNWdjjSAbwBQVVfeXFMTmFHY2Z0V0pDdmNPcVpyVVhTOHN4SHVMV2dPbGJmeXljLU14dnBSdkVLTzE4NzEzak1vWGc2QWNkUHFlN1ZMaWdmNnJaNExFS05uZ0VTcWhxZVd2aG5KQ3l2MzlKaTZYNU5fZWdGTGtkelA5MEsyYUVsTjVPb0dzTUc5aC1YaTFvNEo5UUJLMk9HY05TSEZrcFhXR0xJTTVJNS1VMHVjTk9UV1AyWWpUZ24xWnh5UkxiLW1BNEM?oc=5 |
| news | The Washington Post | wire_or_major | 2026-05-07T07:00:00Z | As Marcomentum sweeps the internet, Rubio, White House swear off 2028 talk - The Washington Post | https://news.google.com/rss/articles/CBMihwFBVV95cUxPUHRKbzNrVkM2aXNMR0NzRHJlc0FNRXlGRmZLTHJIdEZzMFNtNFdlUFZZaHdTTG9ydVdVVXMwX3N5RnpsZ1k3RlBwdnJ4NGZ6RTBFZXVIbW9XeThVcEo2b0lRaVNhYV9TX2hPUjlrR1ZScm0yR0xjTmEyOFhlLXZJX1Vhel9jeTg?oc=5 |
| news | Axios | wire_or_major | 2025-07-13T07:00:00Z | Why Trump can't revoke native-born U.S. citizenship - Axios | https://news.google.com/rss/articles/CBMiggFBVV95cUxOU3Z5RWlfQzNhVTBhSFJxYVhITXI2VmtQOE0wZkdld0NkcnEwZnl6X3ZMOWNOVGNuMGpETTg2MkJvZ2t4Mkc4d0NHdThSbTFmNjJIU0VEZkYtWVpCbmtCMDQzNDRRTlVSMFZjbHhVSjYwU2l6U2ZJUTh0NE12bVZxSmVR?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0010`
- Confidence: `0.6000`
- Edge: `-0.0065`
- Reasoning: Elon Musk is constitutionally ineligible to be U.S. president under the natural-born citizen requirement because he was born in South Africa, making a YES resolution extremely unlikely absent a constitutional amendment or extraordinary legal reinterpretation before 2028. However, the market already prices YES below 1%, so the NO edge is only about 0.65 percentage points, far below the required conservative-trading threshold. Capital preservation favors no trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.001,
  "market_probability": 0.0075,
  "edge": 0.0065,
  "confidence": 0.6,
  "reasoning": "Elon Musk is constitutionally ineligible to be U.S. president under the natural-born citizen requirement because he was born in South Africa, making a YES resolution extremely unlikely absent a constitutional amendment or extraordinary legal reinterpretation before 2028. However, the market already prices YES below 1%, so the NO edge is only about 0.65 percentage points, far below the required conservative-trading threshold. Capital preservation favors no trade.",
  "timeline_summary": "The latest 2026 election coverage focuses on conventional 2028 contenders such as J.D. Vance and Marco Rubio, not Musk as a viable candidate. Earlier 2025-2026 articles discuss Musk-related betting/speculation and legal eligibility questions; these are pre-event signals, not evidence of a viable candidacy or eligibility change. No post-event resolution evidence exists because the 2028 election has not occurred.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Evidence set is mostly aggregators, odds articles, and speculative political coverage; under the evidence rules confidence is capped at 0.60 despite the strong underlying legal barrier.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Could Elon Musk run for president, given that he was not born in the US? Here’s what the law says - Diario AS",
      "url": "https://news.google.com/rss/articles/CBMixgFBVV95cUxNRkF0TnhsQmdBckpkQlFDZE0yckoyTDd5UDBUQjZHS1NVVFF3RWZ1MldrclhIWHp5Z3dQZk52MHd3SmNCdFRyRG5CSFdhV1dfRDk5bk9rWmplRjhKX3h4dk5lUFk1NG1EdXc0aUUzdEo1ODZCODZ0TGgxSDFkZUZUYjhmaG1kU0NPNkZKTFV4Nll1Zkg3ZVBzbm1hR3pKcnhoc1F1M1VLRk1OdnIyb0tvU0ljZEFNdU1OM1pxTTV0SEZibHd4R1HSAdoBQVVfeXFMTk9Jekd2S0xMR05OZDEwM0h4MjgzeHA0Y0lqWTdjMFRydTlLWEc5ekZzQ213OUdkZUd2QWt6RjZmTDJQTk1LOEV3QWJjZm13anZUUS1idWtjQkNhSTZtOFFfeVdjeW11V21wU1pTb0VOVjBZbkdNWDJ4Z3RBWC1jLW5QcWY5ZjcxSloxSUhISHpENWt6N...
```

## 91. Will Andy Beshear win the 2028 US Presidential Election?

- Top market ID: `561237`
- Condition ID: `0x09ad4955c170d46c6d80b5f554435b19e229ff7dbe55370892b64782336cc3b9`
- YES/NO price: `0.0105` / `0.9895`
- Duration: `67379 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/16e538af-0d82-40f4-813e-e3ecad463605.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561237`
- Selected condition: `0x09ad4955c170d46c6d80b5f554435b19e229ff7dbe55370892b64782336cc3b9`
- Selected question: Will Andy Beshear win the 2028 US Presidential Election?
- Matches top market: `true`

### Search Plan
- Keywords: `Andy Beshear, 2028 US Presidential Election, Democratic nominee 2028, US presidential election winner 2028, Kentucky governor presidential run`
- Queries:
  - Andy Beshear 2028 presidential election prediction market
  - Will Andy Beshear run for president in 2028
  - 2028 US presidential election odds Andy Beshear
  - Andy Beshear Democratic nominee 2028 odds
  - 2028 presidential election winner prediction market

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Andy Beshear 2028 presidential election prediction market | 10 | 17 | news:ok(15), reddit:ok(2) |
| Will Andy Beshear run for president in 2028 | 10 | 34 | news:ok(15), reddit:ok(20) |
| 2028 US presidential election odds Andy Beshear | 10 | 18 | news:ok(15), reddit:ok(3) |
| Andy Beshear Democratic nominee 2028 odds | 10 | 17 | news:ok(15), reddit:ok(2) |

### Evidence Quality
- Results: `40` total, `40` dated, `2` fresh within 7d, `14` recent within 30d, `5` older than 365d, `0` missing dates
- Time range: `2024-12-12T18:51:14+00:00` to `2026-06-27T09:01:00+00:00`
- Best source tier: `wire_or_major`
- Source tiers: `wire_or_major=1, market_data_or_odds=24, aggregator=10, social=5`
- Top publishers: `City & State New York=7, reddit.com=4, Asbury Park Press=3, Covers.com=3, Federal News Network=3, Just Jared=3, Lexington Herald Leader=3, DeFi Rate=2`

### Evidence Sample
| Source | Publisher | Tier | Published | Title | URL |
|---|---|---|---|---|---|
| news | The New York Times | wire_or_major | 2026-06-27T09:01:00Z | Riding Into 2028: On the Midterms Trail, Andy Beshear Eyes a Bigger Prize - The New York Times | https://news.google.com/rss/articles/CBMikAFBVV95cUxOSWpFam4wWmtjNFFsSjY3WjF1SHVaRnlBYzY5TGJGQTRXNEdzTGhWdWgtLXFndEp4Y0RJZHl2RF9Rc0VjSVcxc0d5bzRDeXVtQzR3VXVteTkyc2tUUVd2S3F3WkRRRHh1V0psOHR6REZxRF9GVXVGd0dKT0RqSGRYNG9LSlMtMHBsa1pBc2h0Tng?oc=5 |
| news | Newsweek | aggregator | 2026-06-26T15:43:00Z | New Poll Shows How Top 2028 Potential Democratic Candidates Have Shifted - Newsweek | https://news.google.com/rss/articles/CBMiqgFBVV95cUxORVE3S3Nxd0JZdHpSSGlXUjZvVXhqLXRyX0VYNXMySEtYVG5iZjVWczROMnNGYTg3a2wtZnBkU1RsNUg5Zlo3ODQxUVh6VFh0SEgwQmJZUVpSUnl3TTZvSVd1QmJtNTQ2bmxkVnZOMVJfLUhWa0FmWTVjQ0J2eHhBbHdEYUdleWliSmJvVkNvSVA2S3dsQ0p3Uzd5SWtxMG9iVmNjb1FsRzFzZw?oc=5 |
| news | Covers.com | market_data_or_odds | 2026-06-17T10:39:00Z | 2028 Democratic Presidential Nominee Odds & Prediction Markets - Covers.com | https://news.google.com/rss/articles/CBMijwFBVV95cUxQU1huWWQwTnJrdzRPQW9USGF4SEpiN0t1VHlMU1AteHVUU085bHZrelFRNXNacFJnVUpvakI3TXJDTGwxTUZxbUtrWUxsRFNJYkV4cEJsZ3ZUSGE1VDJpM2NoLWVheW5FZHRsanJtX1JrV3g2SFNHajV6MDF5OHNtb3M4ZFJfSzBTbTdzVHY1bw?oc=5 |
| news | City & State New York | market_data_or_odds | 2026-06-11T06:03:10Z | Andy Beshear - 2026 Election Polls & Odds - City & State New York | https://news.google.com/rss/articles/CBMifkFVX3lxTE94WVFTRkVJVWlUYlRDVzdjcEtXQWh3aTJPbER2VXprbHFNTm4zVC1SVjdnSl85ZmtDanJ0N0p3UzRyUHU1V1lnSEIwUm1vWmYzcjlJNmlfalVMUFRpRTVTczFsZUtOYk5EY2VBWDQ4cm9QWVc4ZEtnNVVFZ0xmQQ?oc=5 |
| news | City & State New York | market_data_or_odds | 2026-06-12T03:33:33Z | 2028 New York president Democratic Primary \| Polls & Odds - City & State New York | https://news.google.com/rss/articles/CBMiigFBVV95cUxOZDhnZ2NuUGt6NmhWaFJiZVlFQWJHbEdFeFFIZ3JIVU9YaV9Ld21PSFFwekpBd2pfZVZITzVfNFA0emFXa05GVGNUcjliRWdJRXpUbjVTVHBYVG8yTzI0bC14Qy1tcldGUGtWZDQ0ZC0tS3d6WHdMd0VWTUxwaEpET1JZNGdiOVpyR2c?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0350`
- Confidence: `0.5800`
- Edge: `0.0245`
- Reasoning: Beshear appears to be actively positioning for a possible 2028 Democratic presidential run, with recent major-media coverage and early-state campaigning. However, the question is whether he wins the entire 2028 presidential election, not merely whether he runs or becomes a serious contender. The path requires winning a crowded Democratic nomination and then the general election. The market price of about 1.05% may be low, but the estimated edge is far below the conservative 8-point threshold, and the evidence is mostly early-cycle positioning and odds chatter rather than decisive electoral evidence.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.035,
  "market_probability": 0.0105,
  "edge": 0.0245,
  "confidence": 0.58,
  "reasoning": "Beshear appears to be actively positioning for a possible 2028 Democratic presidential run, with recent major-media coverage and early-state campaigning. However, the question is whether he wins the entire 2028 presidential election, not merely whether he runs or becomes a serious contender. The path requires winning a crowded Democratic nomination and then the general election. The market price of about 1.05% may be low, but the estimated edge is far below the conservative 8-point threshold, and the evidence is mostly early-cycle positioning and odds chatter rather than decisive electoral evidence.",
  "timeline_summary": "Newest relevant evidence is pre-event: late June 2026 reporting says Beshear is campaigning for Democrats in early/politically relevant states and eyeing 2028. No post-event or decisive nomination/general-election evidence exists because the election is still far in the future.",
  "source_quality": "mixed",
  "confidence_cap_reason": "Long-horizon pre-event speculation; most evidence is aggregators/odds roundups, with only limited major-media reporting on early positioning.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Riding Into 2028: On the Midterms Trail, Andy Beshear Eyes a Bigger Prize - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMikAFBVV95cUxOSWpFam4wWmtjNFFsSjY3WjF1SHVaRnlBYzY5TGJGQTRXNEdzTGhWdWgtLXFndEp4Y0RJZHl2RF9Rc0VjSVcxc0d5bzRDeXVtQzR3VXVteTkyc2tUUVd2S3F3WkRRRHh1V0psOHR6REZxRF9GVXVGd0dKT0RqSGRYNG9LSlMtMHBsa1pBc2h0Tng?oc=5",
      "summary": "Major-media report indicates Beshear is using midterm campaigning to raise his national profile and is plausibly looking toward 2028."
    },
    {
      "source": "news",
      "title": "Road to 2028: Beshear campaigns for Democrats in Iowa, Nevada, Ohio - Lexington Herald Leader",
      "url": "http...
```
