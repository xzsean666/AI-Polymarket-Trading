# Polymarket Top Market Audit

- Generated at: 2026-07-02 07:29:24.136862679 UTC
- Config: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../configs/production.example.toml`
- LLM: `openai` / `gpt-5.5`
- Search sources: `news, reddit`
- Limit: `100`
- Top market fetch limit: `100`
- Concurrency: `2`
- Per-market timeout seconds: `180`
- Problem markets: `2`

## Summary

| # | Top Market | YES | NO | Match | AI P(YES) | Gap | Action | Conf | Risk | Evidence | Flags |
|---:|---|---:|---:|---|---:|---:|---|---:|---|---:|---|
| 1 | Will USA win the 2026 FIFA World Cup? | 0.0275 | 0.9725 | yes | 0.0300 | 0.0025 | NoTrade | 0.42 | decision_not_executable | 5 | low_confidence |
| 2 | Will Mexico win the 2026 FIFA World Cup? | 0.0365 | 0.9635 | yes | 0.0600 | 0.0235 | BuyYes | 0.43 | price_stale | 5 | low_confidence |
| 3 | Will Morocco win the 2026 FIFA World Cup? | 0.0245 | 0.9755 | yes | 0.0220 | -0.0025 | NoTrade | 0.43 | decision_not_executable | 5 | low_confidence |
| 4 | Will Croatia win the 2026 FIFA World Cup? | 0.0035 | 0.9965 | yes | 0.0070 | 0.0035 | NoTrade | 0.32 | decision_not_executable | 5 | low_confidence |
| 5 | Will Egypt win the 2026 FIFA World Cup? | 0.0015 | 0.9985 | yes | 0.0020 | 0.0005 | NoTrade | 0.35 | decision_not_executable | 5 | low_confidence |
| 6 | Will Belgium win the 2026 FIFA World Cup? | 0.0155 | 0.9845 | yes | 0.0005 | -0.0150 | BuyNo | 0.82 | price_stale | 5 |  |
| 7 | Will Canada win the 2026 FIFA World Cup? | 0.0025 | 0.9975 | yes | 0.0030 | 0.0005 | NoTrade | 0.35 | decision_not_executable | 5 | low_confidence |
| 8 | Will Paraguay win the 2026 FIFA World Cup? | 0.0015 | 0.9985 | yes | 0.0150 | 0.0135 | BuyYes | 0.55 | confidence_too_low | 5 | low_confidence |
| 9 | Will Cape Verde win the 2026 FIFA World Cup? | 0.0005 | 0.9995 | yes | 0.0000 | -0.0005 | BuyNo | 0.86 | price_stale | 5 |  |
| 10 | Will Argentina win the 2026 FIFA World Cup? | 0.1805 | 0.8195 | yes | 0.1700 | -0.0105 | NoTrade | 0.45 | decision_not_executable | 5 | low_confidence |
| 11 | Will Norway win the 2026 FIFA World Cup? | 0.0195 | 0.9805 | yes | 0.0180 | -0.0015 | NoTrade | 0.35 | decision_not_executable | 5 | low_confidence |
| 12 | Will Portugal win the 2026 FIFA World Cup? | 0.0600 | 0.9400 | yes | 0.0550 | -0.0050 | NoTrade | 0.43 | decision_not_executable | 5 | low_confidence |
| 13 | Will France win the 2026 FIFA World Cup? | 0.3515 | 0.6485 | yes | 0.3400 | -0.0115 | NoTrade | 0.55 | decision_not_executable | 5 | low_confidence |
| 14 | Will Algeria win the 2026 FIFA World Cup? | 0.0005 | 0.9995 | yes | 0.0020 | 0.0015 | BuyYes | 0.45 | price_stale | 5 | low_confidence |
| 15 | Will Colombia win the 2026 FIFA World Cup? | 0.0245 | 0.9755 | yes | 0.0320 | 0.0075 | NoTrade | 0.42 | decision_not_executable | 5 | low_confidence |
| 16 | Will Ghana win the 2026 FIFA World Cup? | 0.0005 | 0.9995 | yes | 0.0045 | 0.0040 | BuyYes | 0.45 | price_stale | 5 | low_confidence |
| 17 | Will Australia win the 2026 FIFA World Cup? | 0.0015 | 0.9985 | yes | 0.0012 | -0.0003 | NoTrade | 0.36 | decision_not_executable | 5 | low_confidence |
| 18 | Will Switzerland win the 2026 FIFA World Cup? | 0.0075 | 0.9925 | yes | 0.0080 | 0.0005 | NoTrade | 0.34 | decision_not_executable | 5 | low_confidence |
| 19 | Will Austria win the 2026 FIFA World Cup? | 0.0015 | 0.9985 | yes | 0.0040 | 0.0025 | BuyYes | 0.45 | confidence_too_low | 5 | low_confidence |
| 20 | Will Spain win the 2026 FIFA World Cup? | 0.0995 | 0.9005 | yes | 0.1100 | 0.0105 | NoTrade | 0.42 | decision_not_executable | 5 | low_confidence |
| 21 | Will Brazil win the 2026 FIFA World Cup? | 0.0645 | 0.9355 | yes | 0.0800 | 0.0155 | NoTrade | 0.32 | decision_not_executable | 5 | low_confidence |
| 22 | Will England win the 2026 FIFA World Cup? | 0.0825 | 0.9175 | yes | 0.0850 | 0.0025 | NoTrade | 0.44 | decision_not_executable | 5 | low_confidence |
| 23 | Will Jesus Christ return before 2027? | 0.0185 | 0.9815 | yes | 0.0000 | -0.0185 | BuyNo | 0.76 | confidence_too_low | 5 |  |
| 24 | Will Oprah Winfrey win the 2028 Democratic presidential nomination? | 0.0075 | 0.9925 | yes | 0.0020 | -0.0055 | NoTrade | 0.66 | decision_not_executable | 5 |  |
| 25 | Will LeBron James win the 2028 US Presidential Election? | 0.0065 | 0.9935 | yes | 0.0003 | -0.0062 | BuyNo | 0.74 | price_stale | 5 |  |
| 26 | Will Bernie Sanders win the 2028 Democratic presidential nomination? | 0.0075 | 0.9925 | yes | 0.0020 | -0.0055 | BuyNo | 0.86 | price_stale | 5 |  |
| 27 | Will Chelsea Clinton win the 2028 Democratic presidential nomination? | 0.0085 | 0.9915 | yes | 0.0020 | -0.0065 | NoTrade | 0.62 | decision_not_executable | 5 |  |
| 28 | Will Andrew Yang win the 2028 Democratic presidential nomination? | 0.0065 | 0.9935 | yes | 0.0030 | -0.0035 | NoTrade | 0.55 | decision_not_executable | 5 | low_confidence |
| 29 | Will Byron Donalds win the 2028 Republican presidential nomination? | 0.0075 | 0.9925 | no | n/a | n/a | n/a | n/a | n/a | 0 | workflow_timeout |
| 30 | Will Hunter Biden win the 2028 Democratic presidential nomination? | 0.0065 | 0.9935 | yes | 0.0010 | -0.0055 | NoTrade | 0.62 | decision_not_executable | 5 |  |
| 31 | Will Hillary Clinton win the 2028 Democratic presidential nomination? | 0.0075 | 0.9925 | yes | 0.0030 | -0.0045 | NoTrade | 0.62 | decision_not_executable | 5 |  |
| 32 | Will LeBron James win the 2028 Democratic presidential nomination? | 0.0075 | 0.9925 | yes | 0.0010 | -0.0065 | BuyNo | 0.72 | price_stale | 5 |  |
| 33 | Will Tim Walz win the 2028 US Presidential Election? | 0.0065 | 0.9935 | yes | 0.0080 | 0.0015 | NoTrade | 0.28 | decision_not_executable | 5 | low_confidence |
| 34 | Will George Clooney win the 2028 Democratic presidential nomination? | 0.0065 | 0.9935 | yes | 0.0030 | -0.0035 | NoTrade | 0.58 | decision_not_executable | 5 | low_confidence |
| 35 | Will Tim Walz win the 2028 Democratic presidential nomination? | 0.0065 | 0.9935 | yes | 0.0100 | 0.0035 | NoTrade | 0.32 | decision_not_executable | 5 | low_confidence |
| 36 | Will Mike Pence win the 2028 Republican presidential nomination? | 0.0065 | 0.9935 | yes | 0.0020 | -0.0045 | NoTrade | 0.72 | decision_not_executable | 5 |  |
| 37 | Will Beto O’Rourke win the 2028 Democratic presidential nomination? | 0.0065 | 0.9935 | yes | 0.0030 | -0.0035 | NoTrade | 0.58 | decision_not_executable | 5 | low_confidence |
| 38 | Will Kim Kardashian win the 2028 Democratic presidential nomination? | 0.0065 | 0.9935 | yes | 0.0010 | -0.0055 | NoTrade | 0.58 | decision_not_executable | 5 | low_confidence |
| 39 | Will Phil Murphy win the 2028 Democratic presidential nomination? | 0.0065 | 0.9935 | yes | 0.0030 | -0.0035 | NoTrade | 0.46 | decision_not_executable | 5 | low_confidence |
| 40 | Strait of Hormuz traffic returns to normal by end of June? | 0.0025 | 0.9975 | yes | 0.0010 | -0.0015 | BuyNo | 0.62 | price_stale | 5 |  |
| 41 | Will MrBeast win the 2028 Democratic presidential nomination? | 0.0075 | 0.9925 | yes | 0.0001 | -0.0074 | BuyNo | 0.92 | price_stale | 5 |  |
| 42 | Will the U.S. invade Iran before 2027? | 0.1350 | 0.8650 | yes | 0.1000 | -0.0350 | NoTrade | 0.35 | decision_not_executable | 5 | low_confidence |
| 43 | Will Zohran Mamdani win the 2028 Democratic presidential nomination? | 0.0075 | 0.9925 | yes | 0.0005 | -0.0070 | BuyNo | 0.86 | price_stale | 5 |  |
| 44 | Will Liz Cheney win the 2028 Democratic presidential nomination? | 0.0075 | 0.9925 | yes | 0.0020 | -0.0055 | BuyNo | 0.67 | price_stale | 5 |  |
| 45 | Will China invade Taiwan by end of 2026? | 0.0365 | 0.9635 | yes | 0.0200 | -0.0165 | NoTrade | 0.62 | decision_not_executable | 5 |  |
| 46 | Will Kim Kardashian win the 2028 US Presidential Election? | 0.0065 | 0.9935 | yes | 0.0003 | -0.0062 | BuyNo | 0.72 | price_stale | 5 |  |
| 47 | Will Roberto Sánchez Palomino win the 2026 Peruvian presidential election? | 0.0005 | 0.9995 | yes | 0.0002 | -0.0003 | NoTrade | 0.78 | decision_not_executable | 5 |  |
| 48 | Will Vivek Ramaswamy win the 2028 US Presidential Election? | 0.0065 | 0.9935 | yes | 0.0050 | -0.0015 | NoTrade | 0.35 | decision_not_executable | 5 | low_confidence |
| 49 | Will John Thune win the 2028 Republican presidential nomination? | 0.0065 | 0.9935 | yes | 0.0040 | -0.0025 | NoTrade | 0.56 | decision_not_executable | 5 | low_confidence |
| 50 | Will Gina Raimondo win the 2028 Democratic presidential nomination? | 0.0075 | 0.9925 | yes | 0.0030 | -0.0045 | BuyNo | 0.68 | price_stale | 5 |  |
| 51 | Will Jasmine Crockett win the 2028 Democratic presidential nomination? | 0.0065 | 0.9935 | yes | 0.0050 | -0.0015 | NoTrade | 0.43 | decision_not_executable | 5 | low_confidence |
| 52 | Will the US confirm that aliens exist before 2027? | 0.0650 | 0.9350 | yes | 0.0250 | -0.0400 | BuyNo | 0.62 | price_stale | 5 |  |
| 53 | Will Kristi Noem win the 2028 Republican presidential nomination? | 0.0065 | 0.9935 | yes | 0.0040 | -0.0025 | NoTrade | 0.35 | decision_not_executable | 5 | low_confidence |
| 54 | Will Greg Abbott win the 2028 US Presidential Election? | 0.0085 | 0.9915 | yes | 0.0030 | -0.0055 | NoTrade | 0.66 | decision_not_executable | 5 |  |
| 55 | Will Trump acquire Greenland before 2027? | 0.0535 | 0.9465 | yes | 0.0150 | -0.0385 | BuyNo | 0.72 | price_stale | 5 |  |
| 56 | Will Barack Obama win the 2028 Democratic presidential nomination? | 0.0075 | 0.9925 | yes | 0.0005 | -0.0070 | BuyNo | 0.93 | price_stale | 5 |  |
| 57 | Will Stephen Smith win the 2028 US Presidential Election? | 0.0075 | 0.9925 | yes | 0.0005 | -0.0070 | BuyNo | 0.72 | price_stale | 5 |  |
| 58 | Will Tulsi Gabbard win the 2028 US Presidential Election? | 0.0085 | 0.9915 | yes | 0.0090 | 0.0005 | NoTrade | 0.35 | decision_not_executable | 5 | low_confidence |
| 59 | Will Tom Brady win the 2028 Republican presidential nomination? | 0.0085 | 0.9915 | yes | 0.0015 | -0.0070 | NoTrade | 0.55 | decision_not_executable | 5 | low_confidence |
| 60 | Will Richard Grenell be the leader of Venezuela end of 2026? | 0.0015 | 0.9985 | yes | 0.0002 | -0.0013 | NoTrade | 0.65 | decision_not_executable | 5 |  |
| 61 | Will Sarah Huckabee Sanders win the 2028 Republican presidential nomination? | 0.0075 | 0.9925 | yes | 0.0120 | 0.0045 | NoTrade | 0.25 | decision_not_executable | 5 | low_confidence |
| 62 | Will Raphael Warnock win the 2028 Democratic presidential nomination? | 0.0075 | 0.9925 | yes | 0.0120 | 0.0045 | NoTrade | 0.25 | decision_not_executable | 5 | low_confidence |
| 63 | Will Roy Cooper win the 2028 Democratic presidential nomination? | 0.0095 | 0.9905 | yes | 0.0070 | -0.0025 | NoTrade | 0.43 | decision_not_executable | 5 | low_confidence |
| 64 | Will Gedion Timothewos be the next Prime Minister of Ethiopia? | 0.0025 | 0.9975 | yes | 0.0100 | 0.0075 | NoTrade | 0.25 | decision_not_executable | 5 | low_confidence |
| 65 | Will Katie Britt win the 2028 Republican presidential nomination? | 0.0085 | 0.9915 | yes | 0.0070 | -0.0015 | NoTrade | 0.35 | decision_not_executable | 5 | low_confidence |
| 66 | Will Elon Musk win the 2028 Republican presidential nomination? | 0.0095 | 0.9905 | yes | 0.0010 | -0.0085 | BuyNo | 0.92 | price_stale | 5 |  |
| 67 | Will Kim Kardashian win the 2028 Republican presidential nomination? | 0.0085 | 0.9915 | yes | 0.0010 | -0.0075 | NoTrade | 0.62 | decision_not_executable | 5 |  |
| 68 | Will Nikki Haley win the 2028 US Presidential Election? | 0.0065 | 0.9935 | yes | 0.0080 | 0.0015 | NoTrade | 0.32 | decision_not_executable | 5 | low_confidence |
| 69 | Will Elise Stefanik win the 2028 Republican presidential nomination? | 0.0075 | 0.9925 | yes | 0.0070 | -0.0005 | NoTrade | 0.42 | decision_not_executable | 5 | low_confidence |
| 70 | Will Shimelis Abdisa be the next Prime Minister of Ethiopia? | 0.0020 | 0.9980 | yes | 0.0050 | 0.0030 | NoTrade | 0.22 | decision_not_executable | 5 | low_confidence |
| 71 | Will Adanech Abiebie be the next Prime Minister of Ethiopia? | 0.0040 | 0.9960 | yes | 0.0030 | -0.0010 | NoTrade | 0.42 | decision_not_executable | 5 | low_confidence |
| 72 | Will Jared Polis win the 2028 Democratic presidential nomination? | 0.0075 | 0.9925 | yes | 0.0100 | 0.0025 | NoTrade | 0.25 | decision_not_executable | 5 | low_confidence |
| 73 | Will Gavin Newsom win the 2028 Democratic presidential nomination? | 0.2045 | 0.7955 | yes | 0.1700 | -0.0345 | NoTrade | 0.34 | decision_not_executable | 5 | low_confidence |
| 74 | Will Glenn Youngkin win the 2028 US Presidential Election? | 0.0075 | 0.9925 | yes | 0.0040 | -0.0035 | NoTrade | 0.42 | decision_not_executable | 5 | low_confidence |
| 75 | Will Michelle Obama win the 2028 Democratic presidential nomination? | 0.0115 | 0.9885 | yes | 0.0060 | -0.0055 | NoTrade | 0.58 | decision_not_executable | 5 | low_confidence |
| 76 | Will Frank Donovan be the leader of Venezuela end of 2026? | 0.0015 | 0.9985 | yes | 0.0005 | -0.0010 | NoTrade | 0.72 | decision_not_executable | 5 |  |
| 77 | Will Elon Musk win the 2028 US Presidential Election? | 0.0075 | 0.9925 | yes | 0.0002 | -0.0073 | BuyNo | 0.93 | edge_too_small | 5 |  |
| 78 | Will Cory Booker win the 2028 Democratic presidential nomination? | 0.0085 | 0.9915 | yes | 0.0180 | 0.0095 | NoTrade | 0.35 | decision_not_executable | 5 | low_confidence |
| 79 | Will Jon Stewart win the 2028 Democratic presidential nomination? | 0.0225 | 0.9775 | yes | 0.0100 | -0.0125 | NoTrade | 0.55 | decision_not_executable | 5 | low_confidence |
| 80 | Will Steve Bannon win the 2028 Republican presidential nomination? | 0.0085 | 0.9915 | yes | 0.0040 | -0.0045 | NoTrade | 0.58 | decision_not_executable | 5 | low_confidence |
| 81 | Will Mark Cuban win the 2028 Democratic presidential nomination? | 0.0095 | 0.9905 | yes | 0.0070 | -0.0025 | NoTrade | 0.42 | decision_not_executable | 5 | low_confidence |
| 82 | Will John Fetterman win the 2028 Democratic presidential nomination? | 0.0065 | 0.9935 | yes | 0.0030 | -0.0035 | NoTrade | 0.62 | decision_not_executable | 5 |  |
| 83 | Will Keiko Fujimori win the 2026 Peruvian presidential election? | 0.9995 | 0.0005 | yes | 0.9990 | -0.0005 | NoTrade | 0.93 | decision_not_executable | 5 |  |
| 84 | Will Stephen A. Smith win the 2028 Democratic presidential nomination? | 0.0105 | 0.9895 | yes | 0.0025 | -0.0080 | BuyNo | 0.58 | price_stale | 5 | low_confidence |
| 85 | Will the Iranian regime fall before 2027? | 0.0950 | 0.9050 | yes | 0.0800 | -0.0150 | NoTrade | 0.42 | decision_not_executable | 5 | low_confidence |
| 86 | Will Zohran Mamdani win the 2028 US Presidential Election? | 0.0065 | 0.9935 | yes | 0.0001 | -0.0064 | BuyNo | 0.92 | price_stale | 5 |  |
| 87 | Will Greg Abbott win the 2028 Republican presidential nomination? | 0.0095 | 0.9905 | yes | 0.0040 | -0.0055 | NoTrade | 0.66 | decision_not_executable | 5 |  |
| 88 | Will Josh Hawley win the 2028 Republican presidential nomination? | 0.0085 | 0.9915 | yes | 0.0150 | 0.0065 | NoTrade | 0.35 | decision_not_executable | 5 | low_confidence |
| 89 | Will Matt Gaetz win the 2028 Republican presidential nomination? | 0.0075 | 0.9925 | yes | 0.0060 | -0.0015 | NoTrade | 0.45 | decision_not_executable | 5 | low_confidence |
| 90 | Will Rand Paul win the 2028 Republican presidential nomination? | 0.0095 | 0.9905 | yes | 0.0120 | 0.0025 | NoTrade | 0.35 | decision_not_executable | 5 | low_confidence |
| 91 | Will Andy Beshear win the 2028 US Presidential Election? | 0.0105 | 0.9895 | yes | 0.0220 | 0.0115 | BuyYes | 0.38 | price_stale | 5 | low_confidence |
| 92 | Will Ted Cruz win the 2028 Republican presidential nomination? | 0.0095 | 0.9905 | yes | 0.0180 | 0.0085 | NoTrade | 0.33 | decision_not_executable | 5 | low_confidence |
| 93 | Will Erika Kirk win the 2028 Republican presidential nomination? | 0.0075 | 0.9925 | no | n/a | n/a | n/a | n/a | n/a | 0 | workflow_timeout |
| 94 | Will Michelle Obama win the 2028 US Presidential Election? | 0.0075 | 0.9925 | yes | 0.0040 | -0.0035 | NoTrade | 0.55 | decision_not_executable | 5 | low_confidence |
| 95 | Will Eric Trump win the 2028 US Presidential Election? | 0.0065 | 0.9935 | yes | 0.0050 | -0.0015 | NoTrade | 0.35 | decision_not_executable | 5 | low_confidence |
| 96 | Will Brian Kemp win the 2028 Republican presidential nomination? | 0.0085 | 0.9915 | yes | 0.0150 | 0.0065 | NoTrade | 0.32 | decision_not_executable | 5 | low_confidence |
| 97 | Will Gavin Newsom win the 2028 US Presidential Election? | 0.1225 | 0.8775 | yes | 0.1150 | -0.0075 | NoTrade | 0.25 | decision_not_executable | 5 | low_confidence |
| 98 | Will Berhanu Nega be the next Prime Minister of Ethiopia? | 0.0120 | 0.9880 | yes | 0.0060 | -0.0060 | NoTrade | 0.55 | decision_not_executable | 5 | low_confidence |
| 99 | Will Wes Moore win the 2028 Democratic presidential nomination? | 0.0145 | 0.9855 | yes | 0.0300 | 0.0155 | NoTrade | 0.35 | decision_not_executable | 5 | low_confidence |
| 100 | Will Chris Murphy win the 2028 Democratic presidential nomination? | 0.0085 | 0.9915 | yes | 0.0110 | 0.0025 | NoTrade | 0.32 | decision_not_executable | 5 | low_confidence |

## 1. Will USA win the 2026 FIFA World Cup?

- Top market ID: `558943`
- Condition ID: `0xcdb1f0400949238a63d3e88243d2ada08cd9c2a71985ced9f0cfd5e66354cf90`
- YES/NO price: `0.0275` / `0.9725`
- Duration: `70801 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/d8050125-f341-49e6-ad58-a26bc59ef8a7.json`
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
  - United States 2026 World Cup winner odds
  - 2026 FIFA World Cup winner market USA
  - USMNT 2026 World Cup odds
  - Will USA win the 2026 FIFA World Cup

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| USA win 2026 FIFA World Cup prediction market | 10 | 16 | news:ok(15), reddit:ok(1) |
| United States 2026 World Cup winner odds | 10 | 21 | news:ok(15), reddit:ok(6) |
| 2026 FIFA World Cup winner market USA | 10 | 20 | news:ok(16), reddit:ok(4) |
| USMNT 2026 World Cup odds | 10 | 19 | news:ok(15), reddit:ok(4) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | World Cup Final 2026: Winner Prediction, Odds & Picks - Squawka | https://news.google.com/rss/articles/CBMigAFBVV95cUxPckhjWjFOZS1TVS1BOUMtcnBOSlp0S0tZUUUxV29kTS1uTHh1M3JqVU1YRkc0VGUtUTdiS2xDYl9teFpRNm5rTXNKNFVSTjQycktNSER3c3JoSzJ1OVpqcnZNOUVCbnBQa252a3BsY2ZoOGdiLUF0WEtid3laWGZsWQ?oc=5 |
| news | USA vs. Bosnia and Herzegovina World Cup prediction: Odds, preview, picks, best bet for Round of 32 clash - New York Pos... | https://news.google.com/rss/articles/CBMi1gFBVV95cUxNMkRxSjAtS3Z3YUlsQ013WDQ3UnJvSE1Ca2x4dENQZ1Rqc0hhakNzSEJTV2s5ZmNUeXVRX1RLMVlkZHU0LTF3Tnl4Wmp4RUI2UXQ2Vmp6V3FXb2JQb1VrSlVBQ0toS2t2QTJHbXNKSmRPazdpYUtqM2V6VnNDSnZBWUVkZTVvbVl0dy1QdVZkY2hyZlFFZjRweHREYm9XbVlGOEk5UFBCaWVtNk5SSXdVakNJeGozb2JKQ3dTaG9pcEdwRkVadVRSNExBTFNEZkYxbVB4cHp3?oc=5 |
| news | Canada vs Morocco World Cup round of 16 prediction, odds, preview - USA Today | https://news.google.com/rss/articles/CBMixgFBVV95cUxNR2pHUDdzd01UVlN2bm9nbkp3cG9kU2g2TUI4dEhZcjhBZGJTUmxxTDZ3eW5lN0dxTXhrS3Njc3JFbG0wUGJEbTVoOWZJSmQ0NFhlTnk2d19BOWVDcU5DSWdvN3Noc2RhN0s1anFqR19PbEU5S2FWeURZNkxJdWpnVHd4TDVqUndFVVBBUUE2ZkEzcE1YVGQ3OVRkUHlSLXJuUExZRXdBQjdHSE5YOFVzN083eGZZaWdMdEFMNGZvRUlOMEJwTVE?oc=5 |
| news | Brazil vs Norway World Cup round of 16 prediction, odds, preview - USA Today | https://news.google.com/rss/articles/CBMixAFBVV95cUxPdTRVTUFtd0N0LUd6RUtqSmFPaXU1ZjBHLWxZY1Z2T2F4bDZBazVic1dEaVZjdklvVWUyZWRaR3NSS1ZtcWg4WUctaGtEbWZTcDNQME9aNThTRTdhN2JNeTd3cU5LbVp4V1dOUElfUkNlc1dfQ2FsSk12bm9YZ3l1NUM3OUlSZmZBdEt1NmJ0MmV3dXBJVnRlWGR2LVRnVVRlVlhHblMxSF9idUcwX0o3U1BERzFCYW1PU01ZV09fdjFjbFFF?oc=5 |
| news | USA vs Bosnia and Herzegovina expert predictions, picks for World Cup 2026 - USA Today | https://news.google.com/rss/articles/CBMi1gFBVV95cUxQY1dJVG92enRjaTVKOTF3dG81NENWZlhZamhXOTloYzhKM1FYVG9IbkNJeTBjWWtuUFN4dk5GSVk1enVhQTRWZV9OelFUZnc2UHBuYWZsYjduS3lqakJNZTBvSHBaUWFTVGtVTXloLVBKdHFVcjRrX291S3hYdE5XSHhGZjZ2SVFLOG92SmZXMEE2UGNFb3NGWlVMUEJtNUpOcjVNNTJ2R1E1dHFza2lpZWtBSXhhay1kV2czUVJtcXRRQ01fYjlkZU9mcjhmSHdydlAwUFNR?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0300`
- Confidence: `0.4200`
- Edge: `0.0025`
- Reasoning: The evidence suggests the USA is still alive and has improved its standing, with reports describing the team as a slight favorite or in a toss-up against Belgium in the Round of 16. That raises its title chances above a generic pre-tournament longshot level. However, winning the World Cup would still require multiple wins against increasingly strong opponents, and the broader odds coverage continues to frame France and other traditional powers as favorites. The estimated fair probability is close to the market price, so the edge is too small and uncertain to justify a trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.03,
  "market_probability": 0.0275,
  "edge": 0.0025,
  "confidence": 0.42,
  "reasoning": "The evidence suggests the USA is still alive and has improved its standing, with reports describing the team as a slight favorite or in a toss-up against Belgium in the Round of 16. That raises its title chances above a generic pre-tournament longshot level. However, winning the World Cup would still require multiple wins against increasingly strong opponents, and the broader odds coverage continues to frame France and other traditional powers as favorites. The estimated fair probability is close to the market price, so the edge is too small and uncertain to justify a trade.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "2026 World Cup Odds: USA Opens As Slight Favorites vs. Belgium In Round Of 16",
      "url": "https://news.google.com/rss/articles/CBMijgFBVV95cUxNbmZYU0p3SW5lYTZSQWprbk4zaEFna25hanBPSDd1aDI5bTIzbEtfRFlBYkZqT1FVMXN5Y29JSGNpVV8tR2FoU3k2RGRITXJweUhpMmZxdTdUVmYxLVdveFRyZHFnX3dHbGpjZGlYQm5nWmE1d1JHZU5UZGM1R3RENldmTTl2cTJGZWRPRi130gGOAUFVX3lxTFBlaXB3NUxaR2NJR0phWklXTVd4dVVXSjlKNTdXYVg5YUxJcjlyZFFMU0VvdmNlaDVidnRKRHJCb0hXRXpRc29oek1WU185VW00b256R1VPQjJJYldETG1tbjN0eVZhamxYYm1xZFA3TTRqYnkwNXFjZTVndzljVGE2U1ZUekNHZXN0c2IweHc?oc=5",
      "summary": "USA being listed as a slight favorite against Belgium implies a realistic chance of reaching the quarterfinals, supporting a non-trivial title probability."
    },
    {
      "source": "news",
      "title": "United States vs. Belgium 2026 World Cup odds: Americans in a toss-up to make quarterfinals",
      "url": "https://news.google.com/rss/articles/CBMikwFBVV95cUxPQkoyVnFtRzhFRXh5Y19SR1JQbTd0d2ZOM3BDYm9iQjBKbng5eVIzdzFCN3g5UGZrdExIdXhHckY5aUhFR3pHdWRfMThIVThfX2hGNnNzaWV4U2lqQy1BMk1BTHozYklNNS1sSnlDdi1zd05ReXVCaGx3OXpqZjJaamZnMmZvQnlYWWdQckJQNGFVR1E?oc=5",
      "summary": "The New York Times describes the Belgium match as a toss-up, suggesting US...
```

## 2. Will Mexico win the 2026 FIFA World Cup?

- Top market ID: `558945`
- Condition ID: `0x5ccfe1b69a582d2985db08a8481a0d74c314b1fce9b4711ae2efb2c6467fe6aa`
- YES/NO price: `0.0365` / `0.9635`
- Duration: `69914 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/22c99656-3a3d-4ad0-b10b-688ee15194f2.json`
- Flags: `low_confidence`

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
  - Mexico national team 2026 World Cup outright winner
  - Will Mexico win the 2026 World Cup betting odds
  - 2026 FIFA World Cup champion prediction Mexico

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Mexico win 2026 FIFA World Cup prediction market | 10 | 16 | news:ok(15), reddit:ok(1) |
| 2026 FIFA World Cup winner Mexico odds | 10 | 19 | news:ok(15), reddit:ok(4) |
| Mexico national team 2026 World Cup outright winner | 10 | 16 | news:ok(15), reddit:ok(1) |
| Will Mexico win the 2026 World Cup betting odds | 10 | 16 | news:ok(15), reddit:ok(1) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | World Cup Final 2026: Winner Prediction, Odds & Picks - Squawka | https://news.google.com/rss/articles/CBMigAFBVV95cUxPckhjWjFOZS1TVS1BOUMtcnBOSlp0S0tZUUUxV29kTS1uTHh1M3JqVU1YRkc0VGUtUTdiS2xDYl9teFpRNm5rTXNKNFVSTjQycktNSER3c3JoSzJ1OVpqcnZNOUVCbnBQa252a3BsY2ZoOGdiLUF0WEtid3laWGZsWQ?oc=5 |
| news | Mexico advances to World Cup quarterfinals with 2-0 win over Ecuador - Crypto Briefing | https://news.google.com/rss/articles/CBMinAFBVV95cUxNOHhEYmJzUm5uYm5oM21Pankyd21KRXlNZGVIbDFpZDVlQ1ZJWGlnRVQyUzUzdW5QOG03TEhoVzF1RW8wUGpkX3FGTERHREhUMVUwdi0tNnI3UFpKanVmQWVHYVhhbnFRWllwMmdtbXNaQ1NoSVdjRXllX2s0Tk9PcGp3X2I5bFZhU3FlR2Q4bms5bmdqVFBJdTl0SFU?oc=5 |
| news | Mexico vs. Ecuador World Cup prediction: Odds, picks, best bet for Round of 32 - New York Post | https://news.google.com/rss/articles/CBMiswFBVV95cUxOX25mV3pzbnpnTVgtY0ttOWdKcEdUSEk5TDgwUDlLejJSS3hCV2pSSk1DOWFlbjRNVlVBUWxrMDRSbl9CTWRSSHRYRmg1a2RqQkJrVnpBVFhlbS1FVC12amdWdHBRV1FMM0RLemtTbDFfOG1XbjhpeDFQeXlGazdZaFNpN1d2Nm9RdGZ0dUVESmwyTkdmc0JCM0tjZ2h1NmFUTTA4cEJ4R29qVVNvXzdmcHRaVQ?oc=5 |
| news | Mexico vs Ecuador prediction for World Cup: Trade on markets for World Cup games - Yahoo Sports | https://news.google.com/rss/articles/CBMiiwFBVV95cUxNTUxfbV95Wk9iTElCTjhJNHYtUmFsekZWeFF3a0llWkxablBRTHpOb2lfTTRKUGZTYkJBMllMalpGQXB3UnQxN2I2MXR0dV9kWVpVbTlQZkQ4amNHVmdkVnlvd3JXaWxWVDVidWZFSy1hTTlQMnp4a0xLUXhnbHA5TkNXS2k4ZlJrREZ3?oc=5 |
| news | Experts release updated Mexico-Ecuador World Cup prediction following latest injury updates - OregonLive.com | https://news.google.com/rss/articles/CBMi1gFBVV95cUxNM2pkdWZtN25NYkwwS1F1d2hSXzQtMFZObV9mRFdSMXFaY19jbjJvRkVsOS1panZaX01GN1M1TGdvUTkzMUdQLXBrQmY2Z0tLZU1kMVNsQlhRNlBlQzk3Y2ZSby00cHJSbWxqdk9Sc1h3aWhGUWhHc3pZTTFoaGpBUUNKQk81U0w2azdZdFpPZWRWY0hVRGRBS1RWUl9oSlJ2dkR1UngzMjNpMk9Yb3pwbUNkMHlZeUhJSXhZUG9qanp3bXQ2QVlMVDlPN3ZNeHJhVC0wSnln?oc=5 |

### LLM Decision
- Action: `BuyYes`
- Probability YES: `0.0600`
- Confidence: `0.4300`
- Edge: `0.0245`
- Reasoning: The evidence suggests Mexico may have reached at least the quarterfinal stage and is being discussed as a top-six remaining team, which would make a 3.55% title probability somewhat low. However, the evidence quality is mixed, with some inconsistent matchup headlines and several SEO/betting-style articles, so confidence is limited. If Mexico is indeed in the quarterfinals, a fair probability around 5–7% seems plausible depending on the draw; I estimate 6%.

LLM raw output excerpt:

```json
{
  "action": "buy_yes",
  "probability": 0.06,
  "market_probability": 0.0355,
  "edge": 0.0245,
  "confidence": 0.43,
  "reasoning": "The evidence suggests Mexico may have reached at least the quarterfinal stage and is being discussed as a top-six remaining team, which would make a 3.55% title probability somewhat low. However, the evidence quality is mixed, with some inconsistent matchup headlines and several SEO/betting-style articles, so confidence is limited. If Mexico is indeed in the quarterfinals, a fair probability around 5–7% seems plausible depending on the draw; I estimate 6%.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Mexico advances to World Cup quarterfinals with 2-0 win over Ecuador",
      "url": "https://news.google.com/rss/articles/CBMinAFBVV95cUxNOHhEYmJzUm5uYm5oM21Pankyd21KRXlNZGVIbDFpZDVlQ1ZJWGlnRVQyUzUzdW5QOG03TEhoVzF1RW8wUGpkX3FGTERHREhUMVUwdi0tNnI3UFpKanVmQWVHYVhhbnFRWllwMmdtbXNaQ1NoSVdjRXllX2s0Tk9PcGp3X2I5bFZhU3FlR2Q4bms5bmdqVFBJdTl0SFU?oc=5",
      "summary": "If accurate, Mexico has already reached the quarterfinals, substantially increasing its title chances versus pre-tournament odds."
    },
    {
      "source": "news",
      "title": "Mexico into the top six: Re-ranking the 48 World Cup teams after day 20",
      "url": "https://news.google.com/rss/articles/CBMihwFBVV95cUxPdEVvWWlYZURjWm91RmNiUkpZUUtPWnV2aXhQMENGQzhaOGFIcDFzbmNfaWRINWNMd2oyTGhKSTJfWVFhT2NwdkVfZWVwVUN4NHVZSC1Gb3JIQy1XWFZFaDd4T3RkRm4ycGgwbnZ2aDU5cHdUdFBQU3lJWEMwd2VvZ0tUVkhtQ00?oc=5",
      "summary": "The Athletic reportedly ranks Mexico among the top six teams remaining/performing, supporting a probability above the market's 3.55%."
    },
    {
      "source": "news",
      "title": "Mexico World Cup 2026: Route to final, next match and tactical analysis",
      "url": "https://news.google.com/rss/articles/CBMihgFBVV95cUxNR0tKMHF6b2tGS283Tl9XVmYwaWc2RTdJZUl3UE54WXlmdUVhOE5hZVRuNVFEZHJNeU55YVNVSFJ1Z191ZXNmdFVOekNsZmtqUVJ3SE5JYzFzcEpaaH...
```

## 3. Will Morocco win the 2026 FIFA World Cup?

- Top market ID: `558963`
- Condition ID: `0x37a6de1b21803e5f3fb1965116218215d79963af4f7e51659696366267a63a03`
- YES/NO price: `0.0245` / `0.9755`
- Duration: `59080 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/8b708e52-8064-4b0e-90fe-097e937aea79.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558963`
- Selected condition: `0x37a6de1b21803e5f3fb1965116218215d79963af4f7e51659696366267a63a03`
- Selected question: Will Morocco win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Morocco, 2026 FIFA World Cup, FIFA World Cup winner, Morocco national football team, 2026 World Cup outright`
- Queries:
  - Morocco 2026 FIFA World Cup winner odds
  - Morocco national team 2026 World Cup predictions
  - 2026 FIFA World Cup outright winner Morocco
  - Morocco to win 2026 World Cup betting odds
  - 2026 FIFA World Cup winner market Morocco

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Morocco 2026 FIFA World Cup winner odds | 10 | 18 | news:ok(15), reddit:ok(5) |
| Morocco national team 2026 World Cup predictions | 10 | 17 | news:ok(15), reddit:ok(2) |
| 2026 FIFA World Cup outright winner Morocco | 10 | 15 | news:ok(15), reddit:ok(0) |
| Morocco to win 2026 World Cup betting odds | 10 | 16 | news:ok(15), reddit:ok(3) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Opening odds for Canada vs. Morocco in the FIFA 2026 World Cup - DraftKings Network | https://news.google.com/rss/articles/CBMiqgFBVV95cUxNMENlWE8yODVCblNBdmFxUW5OMHVWeWdmY0xGOHQ1b3lsT290RWREaGFFZFFWNFpGeDl5ZTM0bk5PQTBSaHF3aWMxQXdheWRpRmtBRXZjelVnQUJWZzkwQVhCX1hSNmlpTlA4OUlncnUtRF9Tam1xVG90a1A3R01Pd1JWOGpiTFVDNVlGOWtSRFpGdDJhcHltWjRfYWR3VENvcGk2bHFTalJzQQ?oc=5 |
| news | 2026 FIFA Men's World Cup: How Morocco made the Round of 32 - The New York Times | https://news.google.com/rss/articles/CBMiuAFBVV95cUxOaHUxb3BfazhPR1M0NXhhOWkxa3JycnRZendpcTZBUVdsYjljN1FnbWc1UWVLa092Mmx1Y0tRMXR1MEJPLTdfNG9raUNKUzVkOEsxU3lsYktRMXUxZ2VmMEZDVGplbnAxSHhPWTRFYTBzUHV1MXhtSUVfcEFpa0dHNTNFU2RRdEs2QjdkR0Vlb1d1NFpaX1h2MXZ5UktIUTVBaV83b00wV3ZaSm83T04tMTBoN0lWQ2c2?oc=5 |
| news | Who will win the World Cup 2026? Latest odds, favorites, predictions and FIFA rankings - Bergen Record | https://news.google.com/rss/articles/CBMi1gFBVV95cUxOamxCSmpFd292MWJsSGktejlmZG1aYm1ranM4T2NnRzdVUVBFQWItcVNWd1E4SkVreDRnelBtN0o0bGMwTkFGV3RuUzdPcmd1SjNiMmpoT1Q1a1k4UWFfeUpMcGtkSXBQU1JfRUl1VW9JNVdxcW8yTExaSE1pQUFrQTVuc0NQWUt5RWxhWWNhZVFyUGsxck9BSWZmSUVEbm9aemFsQlpWczdoMGtMS2lyVFowVUhFVUZTUDUzeXpEYU5kSGwzWUNfYlhnMVVWX1lsQm44QmR3?oc=5 |
| news | 2026 World Cup Odds: France Strengthens Grip As Favorites; USA Rises - FOX Sports | https://news.google.com/rss/articles/CBMieEFVX3lxTE1mZHhGU0hWQmRpVVU0UUlEYmduSkxhVk94dGg5eEctenMzUjlHblB6TzBrLVBIUUwtZjk0UHJsVkVlVk5jUkpmSWlHTEtjWXV3T3EwR0IwT3dxSTVFYmtkclotWURpQXpOVVNvdnJRcllpNEFqbTMzONIBeEFVX3lxTE40aldNZG1OMF8tZU4tVURfWkFsSUhPTFJBVjlxUnFYSDIwaEdZbGV0ZDVMZXBFV0tzQ0tDVXZEbngyYW5vM0JSU2RLX2pLNk1TZjd5bVFIR3JBQjhWc2l1clFNMTRYYWxLR3dheWNtT1lQaXhoTk40OA?oc=5 |
| news | Canada vs Morocco World Cup round of 16 prediction, odds, preview - USA Today | https://news.google.com/rss/articles/CBMixgFBVV95cUxNR2pHUDdzd01UVlN2bm9nbkp3cG9kU2g2TUI4dEhZcjhBZGJTUmxxTDZ3eW5lN0dxTXhrS3Njc3JFbG0wUGJEbTVoOWZJSmQ0NFhlTnk2d19BOWVDcU5DSWdvN3Noc2RhN0s1anFqR19PbEU5S2FWeURZNkxJdWpnVHd4TDVqUndFVVBBUUE2ZkEzcE1YVGQ3OVRkUHlSLXJuUExZRXdBQjdHSE5YOFVzN083eGZZaWdMdEFMNGZvRUlOMEJwTVE?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0220`
- Confidence: `0.4300`
- Edge: `-0.0025`
- Reasoning: Morocco appears to have reached the knockout stage and remains live, which gives them a non-negligible chance, especially given their recent World Cup pedigree. However, the available evidence mostly points to France, Argentina, Brazil and other elite teams as stronger favorites, and Morocco likely faces a difficult Round-of-32 match against the Netherlands. A 2.45% market price is plausible and close to my estimate, so the edge is too small and the evidence too headline-level to justify a trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.022,
  "market_probability": 0.0245,
  "edge": -0.0025,
  "confidence": 0.43,
  "reasoning": "Morocco appears to have reached the knockout stage and remains live, which gives them a non-negligible chance, especially given their recent World Cup pedigree. However, the available evidence mostly points to France, Argentina, Brazil and other elite teams as stronger favorites, and Morocco likely faces a difficult Round-of-32 match against the Netherlands. A 2.45% market price is plausible and close to my estimate, so the edge is too small and the evidence too headline-level to justify a trade.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "World Cup 2026 Netherlands vs Morocco Preview And Odds",
      "url": "https://news.google.com/rss/articles/CBMijAFBVV95cUxQUl9TLXBnQUZKeEt3X1dIalQyUGlFYy1RcElHS0RWVmswUWV0SFc1SjktWWNYUFE2bVN5RlBmamJxLVQxU0FwMzVzSF8yVE5Rb3FHUGl6OXJnTHJKZDJzTzluX0sxUE83Y2FldTJjc2lVQW1FVVFiZkZFU2otN2dZUHlNMEdsY1FydVY4Mw?oc=5",
      "summary": "Morocco is still in the tournament and has a knockout fixture against the Netherlands, so their title probability is above that of eliminated teams."
    },
    {
      "source": "news",
      "title": "Netherlands vs Morocco Predictions & Picks: Who Will Win Tonight's World Cup Match?",
      "url": "https://news.google.com/rss/articles/CBMikwFBVV95cUxQOGwtMDN5UlVXbEhhd2FOcjdEeHVwc19jS3FfWXhqRXJubllYbFluVmhmREg2WUViTUVUS0JSd240OFdCMnU2U21MQ3MxdGhFbV9CQ0l5MDE1c19yQ01kVERZbHA0TlItTERBUWVJeTRmTVY4Nno2NGFBenlGYzJkcC1rdk15OUhwYlVkbHpFend0N1U?oc=5",
      "summary": "Match-preview coverage confirms Morocco has advanced to a decisive knockout match, giving them a path to the title if they can upset stronger opponents."
    },
    {
      "source": "news",
      "title": "2026 FIFA World Cup: Favorites to Win and Dark Horses",
      "url": "https://news.google.com/rss/articles/CBMihgFBVV95cUxPRVZYYVRYcUI5cDRQTngwdEpTSnMxMlhKQ1ZDV25hU3J2b2ZFdjgyVDJaN...
```

## 4. Will Croatia win the 2026 FIFA World Cup?

- Top market ID: `558976`
- Condition ID: `0xe5bd80313b8859e3f5761568ac9498866ea9d4419e4d1b6a877a9a9bd2754cb4`
- YES/NO price: `0.0035` / `0.9965`
- Duration: `52674 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/ac63d556-f52d-4c01-aae7-dd9131570fc8.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558976`
- Selected condition: `0xe5bd80313b8859e3f5761568ac9498866ea9d4419e4d1b6a877a9a9bd2754cb4`
- Selected question: Will Croatia win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Croatia, 2026 FIFA World Cup, FIFA World Cup winner, Croatia World Cup odds, 2026`
- Queries:
  - Croatia 2026 FIFA World Cup winner odds
  - Will Croatia win the 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup outright winner Croatia
  - Croatia national team 2026 World Cup chances

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Croatia 2026 FIFA World Cup winner odds | 10 | 17 | news:ok(15), reddit:ok(4) |
| Will Croatia win the 2026 FIFA World Cup prediction market | 10 | 16 | news:ok(15), reddit:ok(3) |
| 2026 FIFA World Cup outright winner Croatia | 10 | 23 | news:ok(25), reddit:ok(0) |
| Croatia national team 2026 World Cup chances | 10 | 24 | news:ok(15), reddit:ok(9) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Ronaldo, Portugal vs. Croatia Top Storylines, Odds, Live Stream for World Cup 2026 - Bleacher Report | https://news.google.com/rss/articles/CBMiuwFBVV95cUxQQXNJTEFFZGp5Q3EzQnA3cVJOMVVsQm1jbnJjYU1iWmlMV1pPZ2tfdEpXRGZzWTlCbHljZnctOVNaNV9mekMybWFEcWE5bjN5cFlROEpKZXVJSnN4T2t0d3RNa0cxanlYRHBfSThwNm5ydlJKMzA1bWR3VkE3SE83X1JsazZGdDYyVThBSkFsRnlkZUlucVRPTGxJdmVSNjgxNEIyX1Jrcy0zTDc2OTQ1anpRc2ZTcm1icWc0?oc=5 |
| news | 2026 World Cup Odds: France Strengthens Grip As Favorites; USA Rises - FOX Sports | https://news.google.com/rss/articles/CBMieEFVX3lxTE1mZHhGU0hWQmRpVVU0UUlEYmduSkxhVk94dGg5eEctenMzUjlHblB6TzBrLVBIUUwtZjk0UHJsVkVlVk5jUkpmSWlHTEtjWXV3T3EwR0IwT3dxSTVFYmtkclotWURpQXpOVVNvdnJRcllpNEFqbTMzOA?oc=5 |
| news | Portugal vs Croatia Preview, Odds and World Cup Team News - rg.org | https://news.google.com/rss/articles/CBMigAFBVV95cUxQMGNPbVJaaGFScUs5cWgxWjVHYmJLdVh1UnpsbkhMU2k1MWxqTEVYbkJTandtR1FoUUw1RF9GWHNObXhRMldkZWRqX2czMU9XLWFUY2dhdDhKeF9BMEw2OVA4aklVNG1VWExOLVdYUjRCakVlV2Q3WlJDZkV5azVXaw?oc=5 |
| news | Portugal vs Croatia Predictions, Odds & Best Bets: Thursday, July 2 World Cup Match - Yahoo Sports | https://news.google.com/rss/articles/CBMijgFBVV95cUxNcVJFVzltaUhoa0NjclhfN1JZWnRwRk9vVnFydWs2LXdkcmFqR2FNSndHczBKQzRkZWdacWZER2tLWFgwblNNaGx0a2stZGRWbzFZNHBoeGpOTHNkR0ZCY002bXZReG9pRVJGZWlzU1IxaUMzYW5RYmMwVFJOYjhrX2U4UFROaHZjWGdLZ013?oc=5 |
| news | World Cup 2026 R32 Portugal vs. Croatia Prediction: Knockout Preview & Best Bets - Yahoo Sports | https://news.google.com/rss/articles/CBMiggFBVV95cUxOcWNzcXlkZE9hUzBHd1NKM01pZ05xRWd2TFFESnRkM2tfbjFRaGRfeG04Vm9lbkxZUFhFZzItX25tby1qNkJKSUd0ZEx2dWxWZXcwMF9xSVdQT00ta0VoMGdPNGFTSGhPazFxeGF2aHJpaEUyODVhTnhWVllqT05XbzFB?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0070`
- Confidence: `0.3200`
- Edge: `0.0035`
- Reasoning: Croatia appears to still be alive in the 2026 World Cup and has reached the Round of 32, which makes a 0.35% market probability look somewhat low for any remaining knockout-stage team. However, the evidence suggests Croatia faces Portugal next and is likely an underdog, while major contenders such as France, Argentina, Spain, England, and Portugal are emphasized more strongly in odds and power-ranking coverage. Because the available evidence is mostly headline-level, betting-preview content and not enough to reliably estimate Croatia's full knockout path, the best action is no_trade despite a small positive estimated edge.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.007,
  "market_probability": 0.0035,
  "edge": 0.0035,
  "confidence": 0.32,
  "reasoning": "Croatia appears to still be alive in the 2026 World Cup and has reached the Round of 32, which makes a 0.35% market probability look somewhat low for any remaining knockout-stage team. However, the evidence suggests Croatia faces Portugal next and is likely an underdog, while major contenders such as France, Argentina, Spain, England, and Portugal are emphasized more strongly in odds and power-ranking coverage. Because the available evidence is mostly headline-level, betting-preview content and not enough to reliably estimate Croatia's full knockout path, the best action is no_trade despite a small positive estimated edge.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Croatia qualifies for World Cup Round of 32 as crypto prediction markets heat up",
      "url": "https://news.google.com/rss/articles/CBMickFVX3lxTFBGLU5NN1NSQkhzMzlPclhDZkw0elpGOWNWZFJKZE1Za1M4UUV1YlR4UldBclRyUTdZdDFaXzFZUEo0Ym0xeDgzS1FCdEJzNnNIZlBSNkxXY3NKOXJtMFo2YVJMcFoyZWFWZVpCVjZIaVdqUQ?oc=5",
      "summary": "Indicates Croatia has qualified for the Round of 32, so the team is still alive in the tournament."
    },
    {
      "source": "news",
      "title": "Croatia to Win World Cup Odds: 2026 Predictions",
      "url": "https://news.google.com/rss/articles/CBMiakFVX3lxTE5Jd3kybDFOZ21TLVY4aXhaWTdFSFdqLUhESkNCSHBqbXdJQTVCZ2I0RmZyUXBkYzJkbnFqZlNVY0RtT25FVkp3U1YwbW1uQnhJVzMxcmpkcWQ5djRPaXVYc3lfclR4RVR3WXc?oc=5",
      "summary": "Specific coverage of Croatia's tournament-winning odds implies the team remains a priced contender, though likely a long shot."
    },
    {
      "source": "news",
      "title": "2026 FIFA World Cup Group L Odds & Predictions: England, Croatia, Ghana & Panama",
      "url": "https://news.google.com/rss/articles/CBMigAFBVV95cUxQTHZEVFlxTW5VUTk5YUQ2Z2VKNkVrQ3NBOS01akVMSTJYNHZSbnpVelp1VklackJnQ3d2Q1NRY3doZ3kt...
```

## 5. Will Egypt win the 2026 FIFA World Cup?

- Top market ID: `558968`
- Condition ID: `0x7412d284c8f63791fec807f9b1f61c6fe61163621775a3dc8686cd2575272abe`
- YES/NO price: `0.0015` / `0.9985`
- Duration: `68270 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/09653250-9606-4df2-af9f-89b903dd9101.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558968`
- Selected condition: `0x7412d284c8f63791fec807f9b1f61c6fe61163621775a3dc8686cd2575272abe`
- Selected question: Will Egypt win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Egypt, 2026 FIFA World Cup, World Cup winner, Egypt national football team, 2026 World Cup`
- Queries:
  - Egypt 2026 FIFA World Cup odds
  - Egypt to win 2026 World Cup prediction market
  - 2026 FIFA World Cup winner odds Egypt
  - Egypt national football team 2026 World Cup qualification
  - Will Egypt win the 2026 FIFA World Cup

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Egypt 2026 FIFA World Cup odds | 10 | 20 | news:ok(15), reddit:ok(5) |
| Egypt to win 2026 World Cup prediction market | 10 | 15 | news:ok(15), reddit:ok(0) |
| 2026 FIFA World Cup winner odds Egypt | 10 | 17 | news:ok(15), reddit:ok(2) |
| Egypt national football team 2026 World Cup qualification | 10 | 33 | news:ok(16), reddit:ok(17) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Australia vs Egypt FIFA World Cup 2026 Preview: Everything you need to know - Goal.com | https://news.google.com/rss/articles/CBMijgFBVV95cUxQb1B3eWdWd1dFa05HYk9JV016alNjeU03OWhESFpwZllRWFRnU2JHYjlBSUJ5cktRTTFoUXVPVnBtY0tsbDJldDlfa2FqX25nQWY0RWtKWFp4dE1WNWZYemxYQjRFd2kxeTlZVUNocXphcDN5cDFQeV81TFVRNFhhWF9PTV92QlpxSjN3MkF3?oc=5 |
| news | Opening odds for Australia vs. Egypt in the 2026 FIFA World Cup Round of 32 - DraftKings Network | https://news.google.com/rss/articles/CBMiuwFBVV95cUxPOElBcHBqU1gwLXhOMV9JWnpZT1h3dnpaenp5YkU0c3dIc1V4RnVUMGlEOU1oNms2dWNaWDJJczV4UW11NnZHUTRxWDNnanBrTjNrZ085NnNDekxEVm5mQTlJQXY5RVhjeEhrNjM5X0d3c05FTS05X19sUldlbFpRRTFsM3prZFpfU0tNZWluNXdsdkU4Yi1OSFcwZmFvOGZWeFBUbktPbkZJc21icThNVXRXTFFVcDlqd2xv?oc=5 |
| news | World Cup 2026 R32 Australia vs. Egypt Prediction: Knockout Preview & Best Bets - OneFootball | https://news.google.com/rss/articles/CBMitwFBVV95cUxPdm1nbjFOclNISjhrcExtOXd0RG5SVnJPM2Y0cEhPVDkzNTB6REN3azZlTHlqTUJsMDExRmhkZ3dSZjlPYkhSWW5iMFBad09SWjlIZEVNd01oSzZqTDRMaG1qRlB6el9oRG4tMjVybUpsUE5NbTFpSnh5R1NySE5xTlNMRlRwb3g1LW5BZ0JXOHlaeVoyVHlSUzBrcHNTNXBtM0ZSck9TT21vQXl3Z1ZTR29zRlhQTlk?oc=5 |
| news | Egypt vs. Iran odds, prediction, time: 2026 World Cup picks, best bets from expert on 23-13 run - CBS Sports | https://news.google.com/rss/articles/CBMiqgFBVV95cUxNSTN3RGx2RzUwcm1uMVdDTFZwVkcyRVQtQ2xkVWNqblgzQjZGSnhodWxDMFlXZ1FVclZ6em1pQlFWXzVfbFgyMVhLcy1Ta2ZUUm9YQVk4QWhaQk00ZVYzM19tbmhXRFdIVEI3RUJuZDBMZmRGbHZiUEM2dTlncjFIbG91MGRtODFVRVZhLWgtRmR5akxOblJnek5SRk9OcDEyVU1XS09qay1oZw?oc=5 |
| news | World Cup 2026 R32 Australia vs. Egypt Prediction: Knockout Preview & Best Bets - Yahoo Sports | https://news.google.com/rss/articles/CBMigwFBVV95cUxPRHVIY3JhVUMwbnVWa1M0M0FLUjBoQ0pjdHhuUUktSWZXYW1oTWxDWHpla21uTHhuUDJTNFhiQXJGWk5CWHd1a1hEdTZtbGVleGNYVTJiTVZiYVczdDhaSWtYZGg5SjZSNmhPR0wxd3hPNDJ0cFBJUEFqV1RfY05hZGhhYw?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0020`
- Confidence: `0.3500`
- Edge: `0.0005`
- Reasoning: Egypt appears to still be alive in the tournament and has reportedly reached a Round of 32 match against Australia, which makes a World Cup win possible. However, the evidence provided is mostly headlines, not detailed odds or model estimates, and there is no indication Egypt is viewed as a serious title contender. At a 0.15% market probability, the price may be slightly low for a team still in the knockouts, but the edge is very small and highly uncertain, so no trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.002,
  "market_probability": 0.0015,
  "edge": 0.0005,
  "confidence": 0.35,
  "reasoning": "Egypt appears to still be alive in the tournament and has reportedly reached a Round of 32 match against Australia, which makes a World Cup win possible. However, the evidence provided is mostly headlines, not detailed odds or model estimates, and there is no indication Egypt is viewed as a serious title contender. At a 0.15% market probability, the price may be slightly low for a team still in the knockouts, but the edge is very small and highly uncertain, so no trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Why VAR ruled Iran’s ‘winner’ offside to put them at risk of World Cup exit as Egypt progress - The Athletic - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMiiwFBVV95cUxOektvNTNPSlB1SHU3bTFlV2NNTl9fLTZfck9BS1JfSklUTGNvVG1pMTI2Y1lkTXZwczFGN3E2N0xoeGtjckZrS005clh0TTdwOTR5N19VSWg4RW9hdWpjWHZTc04zdUtSdXFMc3Biek40VkJ0eUxZYmdYZHA3YlpiUmFaU184TGs5Qjkw?oc=5",
      "summary": "Headline indicates Egypt progressed from the group stage, keeping its title chances alive."
    },
    {
      "source": "news",
      "title": "World Cup 2026 R32 Australia vs. Egypt Prediction: Knockout Preview & Best Bets - Yahoo Sports",
      "url": "https://news.google.com/rss/articles/CBMigwFBVV95cUxPRHVIY3JhVUMwbnVWa1M0M0FLUjBoQ0pjdHhuUUktSWZXYW1oTWxDWHpla21uTHhuUDJTNFhiQXJGWk5CWHd1a1hEdTZtbGVleGNYVTJiTVZiYVczdDhaSWtYZGg5SjZSNmhPR0wxd3hPNDJ0cFBJUEFqV1RfY05hZGhhYw?oc=5",
      "summary": "Egypt is listed in a Round of 32 knockout fixture against Australia, implying it remains in contention."
    },
    {
      "source": "news",
      "title": "Australia vs. Egypt FIFA World Cup 2026 Preview: Everything you need to know - Goal.com",
      "url": "https://news.google.com/rss/articles/CBMijgFBVV95cUxQb1B3eWdWd1dFa05HYk9JV016alNjeU03OWhESFpwZllRWFRnU2JHYjlBSUJ5cktRTTFoUXVPVnBtY0tsbD...
```

## 6. Will Belgium win the 2026 FIFA World Cup?

- Top market ID: `558946`
- Condition ID: `0x32cfa52198e85e070d1b17d1b53c5c3a6aaae7736cdc33fa6aa04d353f0c2811`
- YES/NO price: `0.0155` / `0.9845`
- Duration: `54538 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/2b08c096-688b-4015-a090-78c2c1e637bb.json`

### Market Selection
- Selected ID: `558946`
- Selected condition: `0x32cfa52198e85e070d1b17d1b53c5c3a6aaae7736cdc33fa6aa04d353f0c2811`
- Selected question: Will Belgium win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Belgium, 2026 FIFA World Cup, Belgium national football team, World Cup winner, 2026`
- Queries:
  - Belgium 2026 FIFA World Cup winner prediction market
  - Will Belgium win the 2026 World Cup market
  - 2026 FIFA World Cup outright winner Belgium odds
  - Belgium national team 2026 World Cup betting odds

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Belgium 2026 FIFA World Cup winner prediction market | 10 | 15 | news:ok(15), reddit:ok(0) |
| Will Belgium win the 2026 World Cup market | 10 | 25 | news:ok(18), reddit:ok(7) |
| 2026 FIFA World Cup outright winner Belgium odds | 10 | 15 | news:ok(15), reddit:ok(0) |
| Belgium national team 2026 World Cup betting odds | 10 | 15 | news:ok(15), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | July 1, 2026: Round of 32 Belgium vs Senegal Soccer Prediction Market - Robinhood | https://news.google.com/rss/articles/CBMipwFBVV95cUxOU0JITTZRa000Sm9vanJfclVsQUN0QXFGZXNFbW1YeFNmdzhVVlBjQzQxNncxVG1OaEFBTnVfV1k2dmRmZkJwcnZOMjJLbE4xYi1BS3gwS3FHZVN0bTNYY091U2FRYkc3TktDeWd3aWlGM1lJRk9PM1RxOU1aTVAxelNXSnJoNTNaLXlQdDZKbXdMWDByTjlHcUFFaXgwSV95dlFDMGFEbw?oc=5 |
| news | Belgium's $BELG fan token faces its biggest test as Senegal knocks them out of the 2026 World Cup - Crypto Briefing | https://news.google.com/rss/articles/CBMic0FVX3lxTE5xcXR6UWoxUmphQk13bGo2TTA4TlluR2xmMU1GZ2lLcHRsUWxRcHhJSVV6RjdrTnV1UWdkRE5ZZVFmczVYY3F0bUhpREVzS3B2R2lUMS1rdHZiZUFoeG1HTnk1dzEtazFHSEJoUTE0RGZ5dVU?oc=5 |
| news | Belgium to win World Cup 2026 odds: Outright odds, top goalscorer & odds to win group - Squawka | https://news.google.com/rss/articles/CBMihwFBVV95cUxQZldsWS1sZ1hiMF9vazdVNWE4OUprMmxQQTBEYmlvT1VvLUxxYk1PZzJJUC1seG1MSWFpeE53SVRaNHNPNEtYZjFLNmpMa3QxVUwwbXEtUG80SnpTdEd5UEMtS2pRaEZ4NUlOeGFxOHEwWm00R1ZtNldEd19PdEFXbVVVNGtFbWc?oc=5 |
| news | Belgium vs Senegal prediction for World Cup: Prediction markets for World Cup knockout games - Yahoo Sports | https://news.google.com/rss/articles/CBMijAFBVV95cUxNSHZOWVBXd3YxbGRRczNyVjRleU5WT3BNUFhmX2FRbGRlcWtGcGE1ZU1MQkR1NHZKaER5QXNEUVl0dVRkT2UxejVjSERaUmxOQjZVdUs5RFZGZHdpTHE4aFM5MklkdnVYNnlOeUt6bGFaYmdPSTJ0dW9sU3V2WU5nTnZma2dCVFdEMDNsVg?oc=5 |
| news | USA vs Belgium World Cup predictions, picks, analysis for round of 16 - USA Today | https://news.google.com/rss/articles/CBMiwgFBVV95cUxPX2NDOEFYUHpPTll4QnAtdm5wMDRqTGprR3pyRzFnUWl0RldUdGFPS2ZONEhSTW5SX2Y2ZjNnY2EwVU1LMGFFTkEwTGQyNUZNMFJEbmF4akhvaVJxd3VOYV9ZRl9DR2hiOUJ0MDdDRzUxUnA1YXNncXp4ZkliVzlyR3BvRGxqVFNESlk2Tm9Kcm1pNEdzamdIeXNIdGlwT1dRX3FYdndyQXluVXprNWtYckxaemRwN2k4aGdYRDFhUFlFUQ?oc=5 |

### LLM Decision
- Action: `BuyNo`
- Probability YES: `0.0005`
- Confidence: `0.8200`
- Edge: `0.0150`
- Reasoning: The strongest evidence indicates Belgium has already been eliminated from the 2026 World Cup, specifically by Senegal in the knockout stage. If that report is accurate, Belgium cannot win the tournament, making the fair probability effectively zero. The market still prices Belgium at 1.55%, which appears too high given the elimination evidence. Confidence is not maximal because the most direct elimination headline comes from a crypto-focused outlet, but it is consistent with several other articles placing Belgium in a Senegal knockout matchup.

LLM raw output excerpt:

```json
{
  "action": "buy_no",
  "probability": 0.0005,
  "market_probability": 0.0155,
  "edge": -0.015,
  "confidence": 0.82,
  "reasoning": "The strongest evidence indicates Belgium has already been eliminated from the 2026 World Cup, specifically by Senegal in the knockout stage. If that report is accurate, Belgium cannot win the tournament, making the fair probability effectively zero. The market still prices Belgium at 1.55%, which appears too high given the elimination evidence. Confidence is not maximal because the most direct elimination headline comes from a crypto-focused outlet, but it is consistent with several other articles placing Belgium in a Senegal knockout matchup.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Belgium's $BELG fan token faces its biggest test as Senegal knocks them out of the 2026 World Cup - Crypto Briefing",
      "url": "https://news.google.com/rss/articles/CBMic0FVX3lxTE5xcXR6UWoxUmphQk13bGo2TTA4TlluR2xmMU1GZ2lLcHRsUWxRcHhJSVV6RjdrTnV1UWdkRE5ZZVFmczVYY3F0bUhpREVzS3B2R2lUMS1rdHZiZUFoeG1HTnk1dzEtazFHSEJoUTE0RGZ5dVU?oc=5",
      "summary": "Headline states Senegal knocked Belgium out of the 2026 World Cup, which would make Belgium unable to win."
    },
    {
      "source": "news",
      "title": "Belgium vs Senegal: World Cup Round of 32 preview - Sofascore",
      "url": "https://news.google.com/rss/articles/CBMihgFBVV95cUxNMFZITi1XeDFhNjNheENKX3BtNXdZSjQzTjByeV9raTNTQnpBMnR4bUluOTlPNUtrSEVGbURWaTNRUVF3S3dXTFBpcHVMbDVqNHhRbVRnSEd2a3ltWFZJWTJQcjBXWW41dXdYSU5WWDY4M0hRRm54eWY2M0NJcTJndVVmcGR3dw?oc=5",
      "summary": "Confirms Belgium had a knockout-stage match against Senegal, matching the reported elimination path."
    },
    {
      "source": "news",
      "title": "Belgium vs Senegal prediction for World Cup: Prediction markets for World Cup knockout games - Yahoo Sports",
      "url": "https://news.google.com/rss/articles/CBMijAFBVV95cUxNSHZOWVBXd3YxbGRRczNyVjRleU5WT3BNUFhmX2FRbGRlcWtGcGE1ZU1MQkR1NHZK...
```

## 7. Will Canada win the 2026 FIFA World Cup?

- Top market ID: `558952`
- Condition ID: `0x67443cb1ffb2bf180f7df5b6ca7adff63f7e8e933c7e41405ba118f3e9f8befb`
- YES/NO price: `0.0025` / `0.9975`
- Duration: `66677 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/d039d867-c2e7-42da-a417-0567435a9b22.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558952`
- Selected condition: `0x67443cb1ffb2bf180f7df5b6ca7adff63f7e8e933c7e41405ba118f3e9f8befb`
- Selected question: Will Canada win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Canada, 2026 FIFA World Cup, World Cup winner, Canada national soccer team, 2026 World Cup`
- Queries:
  - Canada win 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup winner Canada odds
  - Canada national soccer team 2026 World Cup chances
  - Will Canada win the 2026 World Cup
  - 2026 FIFA World Cup outright winner Canada

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Canada win 2026 FIFA World Cup prediction market | 10 | 15 | news:ok(15), reddit:ok(0) |
| 2026 FIFA World Cup winner Canada odds | 10 | 19 | news:ok(15), reddit:ok(4) |
| Canada national soccer team 2026 World Cup chances | 10 | 23 | news:ok(15), reddit:ok(10) |
| Will Canada win the 2026 World Cup | 10 | 41 | news:ok(21), reddit:ok(20) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Canada World Cup 2026 odds: Canada to win the World Cup odds, top scorer and stage of elimination - Squawka | https://news.google.com/rss/articles/CBMijwFBVV95cUxQNGdOOTlUSmkyUTBINGlxeWtzLXRLLTlOYU41NjVMVTJtbm9hTHYyakRrSnU5T2xOVGtmUW1fdkxDbUFpaTQ0R2xFMF9ZMkxxOU5CYW9SYjBuamN1T3dkd1NQa0w3VG5rN0psR2pkd05qb25MWHAtbjhUMnBubkxvWHJ1Zy0ySzNjQmZKMEc2aw?oc=5 |
| news | Canada vs Morocco World Cup round of 16 prediction, odds, preview - USA Today | https://news.google.com/rss/articles/CBMixgFBVV95cUxNR2pHUDdzd01UVlN2bm9nbkp3cG9kU2g2TUI4dEhZcjhBZGJTUmxxTDZ3eW5lN0dxTXhrS3Njc3JFbG0wUGJEbTVoOWZJSmQ0NFhlTnk2d19BOWVDcU5DSWdvN3Noc2RhN0s1anFqR19PbEU5S2FWeURZNkxJdWpnVHd4TDVqUndFVVBBUUE2ZkEzcE1YVGQ3OVRkUHlSLXJuUExZRXdBQjdHSE5YOFVzN083eGZZaWdMdEFMNGZvRUlOMEJwTVE?oc=5 |
| news | Canada 2026 World Cup Soccer Team Guide: Preview & Predictions - AL.com | https://news.google.com/rss/articles/CBMiZEFVX3lxTFBSWG01LUxydXdMNFpoSXZiQ2JEemRYWV82cU5PWHdyREJvZFF2dURfU2ZVZm5WdmlKM0dWY19CMV8yQ1BsTERoTUhOZ29WYjZES25ta2xmb1AwVEp2MG5uc0Jzd3g?oc=5 |
| news | South Africa vs Canada Prediction, Odds & Best Bets: 2026 World Cup Round of 32 - Sports Betting Dime | https://news.google.com/rss/articles/CBMivwFBVV95cUxOUDBzQkp3S3V0N3FBZkdTeFh3Um1yNlZNT3lQbGRCZGZ2TUEwVHpQYzdqZ0NteWRzWFpHUkRNNHM0U2FxaUZnNTFnam5rQXdOQXNmUFVudmVwbDI5aS1UdHRiR0F5dHJvQkVseC10VHJNUUd5UmhGT3ZEY2kzSWFRcF8yaTNuTENmYjByamtHbmE3WTlMbEpVMEdKOU9Wb09aQjZpLVcxNnFiNVd1UEwtN0dXRkJoN2NJY2JhV0lYQQ?oc=5 |
| news | Canada to win World Cup 2026 odds: Outright odds, top goalscorer and stage of elimination - Squawka | https://news.google.com/rss/articles/CBMihwFBVV95cUxPYzdTLVQ4bTdteVZGWTVBTHFjM3NmdGV4QlRZRmZWMHFYSWdMaHNZQm96aXFlYUhXSlVyU2JOOU91czdOQ3BCbENLYWlLQlBGVVFOc29yYzA3cjNUZHh5eVhkREtaT1lkOEZoNkpzUGtJUlA0OWpjMUlmbjhNTU50QU4xaUFYOUU?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0030`
- Confidence: `0.3500`
- Edge: `0.0005`
- Reasoning: Canada appears to still be alive in the tournament, with evidence indicating a Round-of-32 win and a Round-of-16 matchup discussion. That makes a nonzero title chance plausible, but Canada remains a long-shot relative to traditional contenders such as France and other favorites. The market price of 0.25% is very low, but without current bracket path, betting odds, injuries, or live match status, the estimated edge is too small and uncertain to justify a trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.003,
  "market_probability": 0.0025,
  "edge": 0.0005,
  "confidence": 0.35,
  "reasoning": "Canada appears to still be alive in the tournament, with evidence indicating a Round-of-32 win and a Round-of-16 matchup discussion. That makes a nonzero title chance plausible, but Canada remains a long-shot relative to traditional contenders such as France and other favorites. The market price of 0.25% is very low, but without current bracket path, betting odds, injuries, or live match status, the estimated edge is too small and uncertain to justify a trade.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "2026 World Cup Odds: Canada Makes More History With Round-Of-32 Win",
      "url": "https://news.google.com/rss/articles/CBMihAFBVV95cUxQOFFXb2plOTdTQmdsYjhHRzhZd3RCTFJIaXVYMlA0WGVOY0d1VmFkX2ZmWlpRMmhGdTA4bF9nNHEwZUxRRFBpVkxOWVo0ZHdkazc5dXVEa1JyMnlpMk9KN2FubC1mSS14TDFnbGMxNEZQNzJoWml5Nml4dGFta3VfT2hJU2bSAYQBQVVfeXFMTi14aGZwMU1uLTEwcy01ZVNPQy1SWndPU3BXYWZ6dHkxdDFWNDRTOUFJWEp5ekVUQlozYWM0VUpkNmhmcVVUeUk3c2Rja0lRaXI2anpLQ055ZlN4VTZLY3BiaFE4V1g2cUJnWW5CaTV5b3hmZ052emhLY3oxamVCcTZTNkRk?oc=5",
      "summary": "Headline indicates Canada won a Round-of-32 match, meaning its title chance is still alive and higher than a pre-tournament extreme long-shot."
    },
    {
      "source": "news",
      "title": "How can Canada upset Morocco in the World Cup round of 16?",
      "url": "https://news.google.com/rss/articles/CBMimgFBVV95cUxNMWg5OUVHOFhaNVk2eTVoNVNrT3BfMTBSdm8tVWEwWlliMVZNS1dCclVtWGk4NWZ1d202bm81UzZsc2ljSWwwUU1zeTdZbFNxQm1WVEUyVXZxZzNLVXRXaWtNNHhYR29sblktdk05X3FZY1I1ZmJMN1M2QU1nV0ZYUk9IRGpYVlBMbFFoMzROcGZrMV9IMk40ejN3?oc=5",
      "summary": "Discussion of a Round-of-16 upset path suggests Canada remains in contention, though framed as an underdog."
    },
    {
      "source": "news",
      "title": "Canada 2026 World Cup Odds: Can the Canadians Keep Their Dream Run Alive?",
      "url": "https://news...
```

## 8. Will Paraguay win the 2026 FIFA World Cup?

- Top market ID: `558956`
- Condition ID: `0x675bba4df50fd123f7fbfbafa67e9b75f4092d85ce0f9148ce78fc945964c856`
- YES/NO price: `0.0015` / `0.9985`
- Duration: `65861 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/8330ed71-ad19-4a0d-9271-555d47ab239e.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558956`
- Selected condition: `0x675bba4df50fd123f7fbfbafa67e9b75f4092d85ce0f9148ce78fc945964c856`
- Selected question: Will Paraguay win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Paraguay, 2026 FIFA World Cup, FIFA World Cup winner, Paraguay national football team, 2026 World Cup odds`
- Queries:
  - Paraguay 2026 FIFA World Cup winner odds
  - Will Paraguay win the 2026 FIFA World Cup prediction market
  - Paraguay national football team 2026 World Cup qualification
  - 2026 FIFA World Cup outright winner Paraguay odds

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Paraguay 2026 FIFA World Cup winner odds | 10 | 25 | news:ok(25), reddit:ok(1) |
| Will Paraguay win the 2026 FIFA World Cup prediction market | 10 | 16 | news:ok(15), reddit:ok(1) |
| Paraguay national football team 2026 World Cup qualification | 10 | 29 | news:ok(17), reddit:ok(12) |
| 2026 FIFA World Cup outright winner Paraguay odds | 10 | 15 | news:ok(15), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Opening odds for Germany vs. Paraguay in the 2026 FIFA World Cup Round of 32 - DraftKings Network | https://news.google.com/rss/articles/CBMivAFBVV95cUxOVmw1NzEzUVBDdmNKWmNrNVAxTWFNc2dkSldOLTJNYjlqaS0taDNQYjhOVnU5WS1kSGlWaUdiTFYwbEJxeDFCSk1mT21jUi1tX1dxMXhfUkRsN05rc1NaVU1mdmFCZzRtRy1WdU5BRnVYeDgta3VYcFh2S3JBdjFuRUdwa3FfeWd3Q2ZIZDBPUkJRZ2xOSTF3eFk2bkpUd2tHQ0V6YTlXTE8ycUUxYU1qeGJ6ZG9JNjREMXZaYg?oc=5 |
| news | 2026 World Cup Odds: Books OK With 'Low-Scoring USA Win', Not Paraguay Repeat - FOX Sports | https://news.google.com/rss/articles/CBMipwFBVV95cUxNUnFpTUhjRXJqaTRrM01ncGt0SW5qYXhUTVIzT2o0a29WdWVwSkh5eUkxQ2VYbjl6S2Vxb2xOckxxQ09WV3ZQYmRPeHJpVTlFdEtQc3o5SE5rT3lYRy0tZ0hDcGdaaW13VmhLNHNPNXhoYUdHREFrY0tta3VvQzdSbXhseDZab2lkYUJfVWNtR1Rhc29xZThqU1BGb3dDWE13MkR4VjdpY9IBpwFBVV95cUxQTGlzLS1RQzhiWm9ZOWdNTzNTdUtBdzhTNTRIRVJ1MTA5dXpkUGJReUNCV295emZvSllWVm1uVFViVG5NNTNab1Ftd3dBTW5ualNRV3FDbDBGY21QNWd1QWlLcFJPazM1eG5PZWotR2FBRWc3YllDR3hhb0RibHhyWGhBNzJSUkNDbXhNbW9pSDd2Z1ptZ2VWR3NpaE9mS1pTeGtCeFZXUQ?oc=5 |
| news | Germany vs. Paraguay odds, prediction, time: 2026 World Cup Round of 32 picks by expert on 18-8 roll - CBS Sports | https://news.google.com/rss/articles/CBMiwgFBVV95cUxNemlEcU9NalVLMjZMTlZfY2RUVGFXRVg2MmNrRkRCSFhrU1hjZUM5UTZiNm0zQ3NhWGdOQ0ZocHpmeEo3dkE4Ul9pdm5zUWoyU2lmNWotemxWamU1bHctU1JiaUJoNTFKcDdYdERUZkFHa3Q2UG5TLXl6YVIyMGpVOXF5NkREbnc2WVJFZUR5cjFPaWxiV05FbmVPWERpUGs1eDNpUVYwWWxUdEgtV2piOHFjMFN3UWh1Z3drN25CWk9oQQ?oc=5 |
| news | Germany vs. Paraguay Odds, Best Bets, Prediction at FIFA World Cup - Yahoo Sports | https://news.google.com/rss/articles/CBMihAFBVV95cUxPMGpYU1FpVkRLQUFvNFlDeWtPRlVMWDdHb3hZRklTMEdCcE10YUQxaHo2dTNJdmR2Sm16OW5ZelJ4NDdhNkxMV29uNHJ2Vm41eG1IWmdOcHlWX3hnYnJyTlEzeVRBTjlaSTlWT05zU1RGbVNiY0VfckxCbFR4WmwyMTgwSnk?oc=5 |
| news | When does USA soccer play next? 2026 USMNT World Cup schedule, how to watch, odds vs Bosnia-Herzegonia - NBC Sports | https://news.google.com/rss/articles/CBMi0wFBVV95cUxQclYtbWpMY2NBVmpBSDdBR2Qzb0V3WEdHWm5iX1lWUTR2ZzNqVHpIdnMtenlYZU81QVQxSFRjbDJVQ1MzRGwyRU5hWE5VRTdkc29UeWV5cGFOTmFRUFU1SWQ4RU5SdzFwclpVeXZYTHBCNFNFUXItcmxJVXppWGQ3eUszRlFidWZoSkpST0kxSmhkV3F3aEliVExEMURaZTZKaWpoTDlqc1phbHJwRTRiVUdFemhBMlNaTG5oRUJFSnNKWmxPZ2Y0LU9NTU5IaE1BOGo0?oc=5 |

### LLM Decision
- Action: `BuyYes`
- Probability YES: `0.0150`
- Confidence: `0.5500`
- Edge: `0.0135`
- Reasoning: The market price implies only a 0.15% chance, which appears too low if the provided evidence is current and accurate. Paraguay reportedly defeated Germany in the Round of 32 and remains alive in the tournament, while Germany has been eliminated. Even as a clear longshot, a team already in the later knockout rounds should generally have a probability materially above 0.15%. However, confidence is limited because the evidence is mostly headlines, some sources are odds/preview aggregators, and there is little detail on Paraguay's remaining bracket path or current squad strength.

LLM raw output excerpt:

```json
{
  "action": "buy_yes",
  "probability": 0.015,
  "market_probability": 0.0015,
  "edge": 0.0135,
  "confidence": 0.55,
  "reasoning": "The market price implies only a 0.15% chance, which appears too low if the provided evidence is current and accurate. Paraguay reportedly defeated Germany in the Round of 32 and remains alive in the tournament, while Germany has been eliminated. Even as a clear longshot, a team already in the later knockout rounds should generally have a probability materially above 0.15%. However, confidence is limited because the evidence is mostly headlines, some sources are odds/preview aggregators, and there is little detail on Paraguay's remaining bracket path or current squad strength.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "World Cup 2026: Paraguay shock Germany to win penalty shootout - BBC",
      "url": "https://news.google.com/rss/articles/CBMiakFVX3lxTFBhMHBmNFB3TW1RZWJiNVV5RlBaRXM5V1U5anRlY0ZmOXU0TFVVdFNlaFVvektkdWZ2c3JmeE85d0RoRlk3RkVNQ1c0eFZ0V2hlZEV1RlA2MHdqSllsMDBzcll1dllYaU1MVnc?oc=5",
      "summary": "Credible headline indicates Paraguay eliminated Germany in a penalty shootout, meaning Paraguay has advanced in the knockout stage and remains eligible to win the World Cup."
    },
    {
      "source": "news",
      "title": "World Cup 2026 winner odds: Latest outright odds after Germany's round of 32 exit - Squawka",
      "url": "https://news.google.com/rss/articles/CBMihgFBVV95cUxPb0oxbGg2ZkN2NDQ1VGtpbi15a3pyTWN2emFlQTltaUhyQU1BSk9iWDZUVmczZXNYV3EtaXNyT3FkcU9BMktDNDI0ZVlGelVnc3NBNGlGNjRTNW1vQ2d0VGliWGc3cFNKa3VIMjd3Y2VOYktIQmdJUnQybkZIRXJ1M3piZGpFZw?oc=5",
      "summary": "Outright winner odds were updated after Germany's Round of 32 exit, supporting that the tournament state has materially changed and Paraguay survived a major knockout match."
    },
    {
      "source": "news",
      "title": "World Cup 2026 R32 Germany vs. Paraguay Predictions and Best Bets - Juvefc.com",
      "url": "ht...
```

## 9. Will Cape Verde win the 2026 FIFA World Cup?

- Top market ID: `558970`
- Condition ID: `0x3bc69cb672591e4fcd2ef856b64b219a906e15d4601b50066ac81a446574dfaf`
- YES/NO price: `0.0005` / `0.9995`
- Duration: `48181 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/91ba7c61-89f1-4004-8ffe-6594aa8c2cb5.json`

### Market Selection
- Selected ID: `558970`
- Selected condition: `0x3bc69cb672591e4fcd2ef856b64b219a906e15d4601b50066ac81a446574dfaf`
- Selected question: Will Cape Verde win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Cape Verde, 2026 FIFA World Cup, FIFA World Cup winner, Cape Verde national football team, World Cup 2026 odds`
- Queries:
  - Cape Verde win 2026 FIFA World Cup prediction market
  - Cape Verde 2026 FIFA World Cup odds
  - Will Cape Verde win the 2026 World Cup
  - 2026 FIFA World Cup winner market Cape Verde
  - Cape Verde national football team World Cup 2026 qualification

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Cape Verde win 2026 FIFA World Cup prediction market | 10 | 15 | news:ok(15), reddit:ok(0) |
| Cape Verde 2026 FIFA World Cup odds | 10 | 17 | news:ok(15), reddit:ok(2) |
| Will Cape Verde win the 2026 World Cup | 10 | 19 | news:ok(15), reddit:ok(5) |
| 2026 FIFA World Cup winner market Cape Verde | 10 | 15 | news:ok(15), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | World Cup 2026 R32 Argentina vs. Cape Verde Prediction: Knockout Preview & Best Bets - Yahoo Sports | https://news.google.com/rss/articles/CBMigwFBVV95cUxNT0lXWWRWbG5PSE84b3FYZmtreExnSW16T29JNXNheTlONXlnWU9fVXpQZmpsRzNVOVQ1LWdnVkpPLTVGV3FkRVlwS0dibWtrTzdpY1FEbjR5eEV6TWpRaWNaMktjeXRicGxMTlE5Vjk4eHRzclBobzBKNlB5U05XODNGUQ?oc=5 |
| news | World Cup 2026 R32 Argentina vs. Cape Verde Prediction: Knockout Preview & Best Bets - Total Football Analysis | https://news.google.com/rss/articles/CBMiswFBVV95cUxPNm5KYWhBQWZnZ2d5M2JMNTVIU0lXQXZRNHU1Sk0wWktlbUZJclpBMHhoYWVaMHM1czZzaDAwTXJNRnVyZXZGZVNqTDJwc2IzcHpMTmU4LVRxRjRhcHgyellCTnN0TU02RkRBMXVyN051eFFSRzZkak03a1R2M3JyRk9JcHRwREZVTER0djBwN192NTl3RWY0dncwaFBIdkZnMS1vRU9La3JpLVp3enRZY0hFNA?oc=5 |
| news | World Cup 2026 R32 Argentina vs Cape Verde Predictions - Juvefc.com | https://news.google.com/rss/articles/CBMiekFVX3lxTFBkRDFjTjc3WlJUMy16aW93Z0RGNFdvTXZ3N3N4ZnBUbDU1eC1LQjRjLUNweGtIR1FtbFM1UUZMcWZuamFBUlNyU3FENzEySW5tR3NqU19GWlFLMnpmWE8zbjFOcnNvQmVFaWczbDFDV0xqTFdmRDdDLTdB?oc=5 |
| news | July 3, 2026: Round of 32 Argentina vs Cabo Verde Soccer Prediction Market - Robinhood | https://news.google.com/rss/articles/CBMirgFBVV95cUxNaGtyQlRXV3lNRGNPYmE4UVJZMjZqck5SUU84UW1pYlc4SnNMUGpCZHNnekZ5T2pZYVpUMWNZYlBJaWp4S3VtaGFtOGxkQWhCWEdLX2tmUEhJMzFieTlwWVVDVnBFQTFaQzY4aGE0cG9EQzVDaXNETi1YUTI2SDdaMFUtNXdpWnNtR2FLUTB2SjZEOGdTVGxYNUFJVDlhM3JBN2Y5QndpRjJBNW9IN2c?oc=5 |
| news | Cape Verde vs Saudi Arabia World Cup prediction, picks, analysis - USA Today | https://news.google.com/rss/articles/CBMi0gFBVV95cUxNUGNZbFV2RC0wTk1mMUgzRVFTZm1SclVnQW1aOWxPRHI5SlhLUDB1eDNRRFpWcUJ4LWhaV0p1djFaUXJwTDJaT3B3UW0zNzdoQWtKWGd6YlVQZnZOdXdyS2xydWtEQWRDTFJtOWlWcDBVX2I0alJJbkJHLXlRNzlZTDN2M3JyaXFLYkl3dTgwc2JFLVhVdlpMdEZET20wRDVoWkdwZG5mVXo4YXBObVdBc0gxalk1d3F3OGtpdXFRMWZ3Y3dmakd4WDMxVy1FNnJ4WFE?oc=5 |

### LLM Decision
- Action: `BuyNo`
- Probability YES: `0.0000`
- Confidence: `0.8600`
- Edge: `0.0005`
- Reasoning: The strongest evidence says Cape Verde has already been eliminated by Argentina in the knockout stage, which would make winning the 2026 World Cup impossible. Other evidence shows Cape Verde only reached the knockouts as a major underdog and faced Argentina, not that they advanced further. The YES price is already extremely low, so the edge is tiny, but directionally the evidence supports NO.

LLM raw output excerpt:

```json
{
  "action": "buy_no",
  "probability": 0.0,
  "market_probability": 0.0005,
  "edge": -0.0005,
  "confidence": 0.86,
  "reasoning": "The strongest evidence says Cape Verde has already been eliminated by Argentina in the knockout stage, which would make winning the 2026 World Cup impossible. Other evidence shows Cape Verde only reached the knockouts as a major underdog and faced Argentina, not that they advanced further. The YES price is already extremely low, so the edge is tiny, but directionally the evidence supports NO.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Cape Verde are smallest nation to reach World Cup knockouts, is Messi’s path to final opening up? - The Athletic - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMikwFBVV95cUxQQmNULWxlQTlxbFJZTXFRX21EYWNLdGVwa1B1M2dxeUkyVmF6Sll1VnBSUDRzY3ZsY0JOZ0RSaS1ZeTk5Tlg5aXY3Wm9fUFZuRThkOTRoRUp6aTVkNmxvclFNaTRpSUdHU3JkM0dNbHZWTm94RmJTZDZSQmlxTFdZYVFBNUJiMmx4S2VLclNnUzJoVUE?oc=5",
      "summary": "Cape Verde reportedly made a historic run to the knockout stage, meaning they were still alive at that point."
    },
    {
      "source": "news",
      "title": "Cape Verde will beat Argentina 1-0 in World Cup clash, predicts president - BBC",
      "url": "https://news.google.com/rss/articles/CBMiWkFVX3lxTE84T1pXT0FLNU1YN0xNenVlTXc3aVFFMjBJWk1JSERadWE2a3BFU3VUWkJoS3RGMkY5RXI5bTBNT1hvR3FNekVQMnRtQWpTWDlYYWtJYXhsd3VnQQ?oc=5",
      "summary": "Cape Verde's president publicly predicted an upset over Argentina, but this is not evidence they actually advanced or could win the tournament."
    }
  ],
  "opposing_evidence": [
    {
      "source": "news",
      "title": "Cape Verde eliminated from World Cup, Argentina advances to Round of 32 - Crypto Briefing",
      "url": "https://news.google.com/rss/articles/CBMinwFBVV95cUxOSU9CVDZGUlVtZ3Fkc1RwQjNfNGxSTXRjTHpzTTBKMHZVVk4weGVaOFhXajE3X2R0TDZvRkhLaDhGTmFmb2drVF9lT196c1prTVBFVUNVWDJsa1RFalo5Y1NraF9zWFRBaE1vM2dNSnpxUm0...
```

## 10. Will Argentina win the 2026 FIFA World Cup?

- Top market ID: `558938`
- Condition ID: `0x0c4cd2055d6ea89354ffddc55d6dbcef9355748112ea952fc925f3db6a5c457f`
- YES/NO price: `0.1805` / `0.8195`
- Duration: `73661 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/6e614eb8-c9b0-4826-9ea9-b4e39c8d6a39.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558938`
- Selected condition: `0x0c4cd2055d6ea89354ffddc55d6dbcef9355748112ea952fc925f3db6a5c457f`
- Selected question: Will Argentina win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Argentina, 2026 FIFA World Cup, World Cup winner, Argentina national football team, 2026`
- Queries:
  - Argentina win 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup winner Argentina odds
  - Argentina 2026 World Cup champion market
  - Will Argentina win the 2026 FIFA World Cup
  - FIFA World Cup 2026 outright winner Argentina

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Argentina win 2026 FIFA World Cup prediction market | 10 | 18 | news:ok(15), reddit:ok(5) |
| 2026 FIFA World Cup winner Argentina odds | 10 | 19 | news:ok(15), reddit:ok(6) |
| Argentina 2026 World Cup champion market | 10 | 27 | news:ok(15), reddit:ok(17) |
| Will Argentina win the 2026 FIFA World Cup | 10 | 45 | news:ok(25), reddit:ok(20) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | World Cup Final 2026: Winner Prediction, Odds & Picks - Squawka | https://news.google.com/rss/articles/CBMigAFBVV95cUxPckhjWjFOZS1TVS1BOUMtcnBOSlp0S0tZUUUxV29kTS1uTHh1M3JqVU1YRkc0VGUtUTdiS2xDYl9teFpRNm5rTXNKNFVSTjQycktNSER3c3JoSzJ1OVpqcnZNOUVCbnBQa252a3BsY2ZoOGdiLUF0WEtid3laWGZsWQ?oc=5 |
| news | Kalshi, Predictstreet Partner to Bolster 2026 World Cup Prediction Markets - Action Network | https://news.google.com/rss/articles/CBMikwFBVV95cUxQQTU0RkJhNjlEWEZOaHQ1TnVnNy1WZ2NKbVBnVU5lRXlvUlh3Z29wY3Q1amtqODBhZGR6SEpKakFScVpyc3p0ZGNJZVJIeThKUlhlbHMtdmNMeDVLblJRaGc4M2VuRDRFXy1sZ3lsRFhlZmxDWmkwS0lyMjF3LWgyLUVtMVFfeVo2S25ucEhZbHA2SVU?oc=5 |
| news | Prediction Markets Pick Their FIFA World Cup Winner as Knockout Rounds Start - BeInCrypto | https://news.google.com/rss/articles/CBMigAFBVV95cUxOZ0tGUjJPeEJadlZzV1NWWmxlSWZGblh5RWNpS1pRV2hfNHlFc3lhNTFibGZHelZPQlVLWS1nRkp4Uy0zSWd5TUhVNWRQSFdRMHhjRjNzeEw5bUYxUzFpZTc4UXBnZ0N5MnZNZUIxdmZFS2dPUmJpVG8zWEdweW5rWQ?oc=5 |
| news | Jordan vs. Argentina prediction: World Cup odds, picks, best bets Saturday - New York Post | https://news.google.com/rss/articles/CBMiogFBVV95cUxQbUhLV2s5M3ltVnRWV2xhQlBLSUU0SEVxZVNQcE1senllaTJBNU51MS1yQVJqLXFsYVptRjVZa0hJX25LTEFDekctaFJEMDEtNW90X1E1aGpfUkxpbE9XcGIyQ1lUcXR2aHN5REVmNTRIa05TRW1OYkdGa1U0VVd2S19uX296WmZEMjRiWkFnZk9CWEpWdGQ1M3dXNTVHT0tKU1E?oc=5 |
| news | Argentina vs. Jordan prediction, Polymarket odds and World Cup preview - Syracuse.com | https://news.google.com/rss/articles/CBMitAFBVV95cUxPbEE0SnJ6UXZJUnU3RFdhdllyRVdYVkg2VUVzdk9laUZHeGFUMW1KOXd3b2QxV0NNNDZBQzF4MEh1eUdiUmdnMUV4ZTUzV3pwczZHOTVxelJBWG5vSXRjWmZzaEM2VlRVX0V3SmtlWHJuS3Z2S21udko0SFNFWVRkcXk4YWxrdm5OQXZ5aTlmN20xSWdzMkpFRFdWek56ZGRzTVB2TFltVzdEN2NEbTVmM2lzdHI?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.1700`
- Confidence: `0.4500`
- Edge: `-0.0105`
- Reasoning: Argentina appears to be a serious contender and likely still alive in the tournament, with evidence referencing an Argentina Round-of-32 matchup and multiple articles specifically tracking Argentina's 2026 World Cup odds. However, the provided evidence is mostly headline-level, lacks concrete odds or model probabilities, and several sources indicate France or other teams are favored. The market price of 18.05% is plausible for a top remaining contender, so the estimated edge is small and not strong enough to justify a trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.17,
  "market_probability": 0.1805,
  "edge": -0.0105,
  "confidence": 0.45,
  "reasoning": "Argentina appears to be a serious contender and likely still alive in the tournament, with evidence referencing an Argentina Round-of-32 matchup and multiple articles specifically tracking Argentina's 2026 World Cup odds. However, the provided evidence is mostly headline-level, lacks concrete odds or model probabilities, and several sources indicate France or other teams are favored. The market price of 18.05% is plausible for a top remaining contender, so the estimated edge is small and not strong enough to justify a trade.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "World Cup 2026 R32 Argentina vs. Cape Verde Prediction: Knockout Preview & Best Bets - Yahoo Sports",
      "url": "https://news.google.com/rss/articles/CBMigwFBVV95cUxNT0lXWWRWbG5PSE84b3FYZmtreExnSW16T29JNXNheTlONXlnWU9fVXpQZmpsRzNVOVQ1LWdnVkpPLTVGV3FkRVlwS0dibWtrTzdpY1FEbjR5eEV6TWpRaWNaMktjeXRicGxMTlE5Vjk4eHRzclBobzBKNlB5U05XODNGUQ?oc=5",
      "summary": "Indicates Argentina is in the knockout stage with a Round-of-32 matchup against Cape Verde, suggesting they remain live and may have a favorable immediate draw."
    },
    {
      "source": "news",
      "title": "Argentina World Cup 2026 odds: Latest odds on Argentina to win the World Cup - Squawka",
      "url": "https://news.google.com/rss/articles/CBMihwFBVV95cUxOM1BPVC1idS1oNHEzcElabVBjTGx6R1BvQ3VtY211dkJkU3RNaklrOFZxZmlWS19iTnN1Y2FjbFJucVl5RUFZbUZxX0dZZEpsal9HMkl5V2oweVJTTGZ1Z1pmY2tUcU5lUTBhamtMU0xyazRIWmJ5Y3dZZnlzRDBZYXowYkpfZVk?oc=5",
      "summary": "Dedicated Argentina odds coverage implies Argentina is among the teams with meaningful title prospects."
    },
    {
      "source": "news",
      "title": "2026 World Cup Argentina trading and preview: Team predictions guide for 2026 soccer - AL.com",
      "url": "https://news.google.com/rss/articles/CBMiaEFVX3lxTE0yaTlwQl...
```

## 11. Will Norway win the 2026 FIFA World Cup?

- Top market ID: `558951`
- Condition ID: `0x7b52405ad0e0d31bfe970940b67d77f24ecedeab8a2361c11148c02a006e325c`
- YES/NO price: `0.0195` / `0.9805`
- Duration: `54651 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/5d6f1db9-7aa3-4d73-a631-61decefc6e02.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558951`
- Selected condition: `0x7b52405ad0e0d31bfe970940b67d77f24ecedeab8a2361c11148c02a006e325c`
- Selected question: Will Norway win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Norway, 2026 FIFA World Cup, FIFA World Cup winner, Norway national football team, 2026 World Cup odds`
- Queries:
  - Norway 2026 FIFA World Cup winner odds
  - Will Norway win the 2026 FIFA World Cup prediction market
  - Norway national football team 2026 World Cup qualification
  - 2026 FIFA World Cup outright winner odds Norway

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Norway 2026 FIFA World Cup winner odds | 10 | 15 | news:ok(15), reddit:ok(0) |
| Will Norway win the 2026 FIFA World Cup prediction market | 10 | 15 | news:ok(15), reddit:ok(0) |
| Norway national football team 2026 World Cup qualification | 10 | 19 | news:ok(15), reddit:ok(4) |
| 2026 FIFA World Cup outright winner odds Norway | 10 | 15 | news:ok(15), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Who will win the World Cup 2026? Latest odds, favorites, predictions and FIFA rankings - Bergen Record | https://news.google.com/rss/articles/CBMi1gFBVV95cUxOamxCSmpFd292MWJsSGktejlmZG1aYm1ranM4T2NnRzdVUVBFQWItcVNWd1E4SkVreDRnelBtN0o0bGMwTkFGV3RuUzdPcmd1SjNiMmpoT1Q1a1k4UWFfeUpMcGtkSXBQU1JfRUl1VW9JNVdxcW8yTExaSE1pQUFrQTVuc0NQWUt5RWxhWWNhZVFyUGsxck9BSWZmSUVEbm9aemFsQlpWczdoMGtMS2lyVFowVUhFVUZTUDUzeXpEYU5kSGwzWUNfYlhnMVVWX1lsQm44QmR3?oc=5 |
| news | Norway vs. Ivory Coast odds, prediction, time: 2026 World Cup Round of 32 picks from expert on 25-14 run - CBS Sports | https://news.google.com/rss/articles/CBMixAFBVV95cUxQWWhyaHVLOEpzcnhjNWp5dFFEX0tTSGlDMUJlSkVLN24yOFdQVGVLSHA1V20wNUpYSnk1NmxZLUJSc0dRaGxRTmlLYVhtQ3FNNTFqWWQ4Mmk2NUQ1aldaanlTVFNxN0hwUlRzd3ZnNzU5OTN1bkJoRGVHN2VVMEdpZlFtenpUZmRzTUprUk1WTnFxM1NTRERnSm5BWU8tRV9PbFhIX0M3U2E4ckxORmxTWFR5cHBiM3FCZUJKeEstUXpVSGlG?oc=5 |
| news | 2026 World Cup Odds: France Strengthens Grip As Favorites; USA Rises - FOX Sports | https://news.google.com/rss/articles/CBMieEFVX3lxTE1mZHhGU0hWQmRpVVU0UUlEYmduSkxhVk94dGg5eEctenMzUjlHblB6TzBrLVBIUUwtZjk0UHJsVkVlVk5jUkpmSWlHTEtjWXV3T3EwR0IwT3dxSTVFYmtkclotWURpQXpOVVNvdnJRcllpNEFqbTMzOA?oc=5 |
| news | Brazil vs Norway World Cup round of 16 prediction, odds, preview - USA Today | https://news.google.com/rss/articles/CBMixAFBVV95cUxPdTRVTUFtd0N0LUd6RUtqSmFPaXU1ZjBHLWxZY1Z2T2F4bDZBazVic1dEaVZjdklvVWUyZWRaR3NSS1ZtcWg4WUctaGtEbWZTcDNQME9aNThTRTdhN2JNeTd3cU5LbVp4V1dOUElfUkNlc1dfQ2FsSk12bm9YZ3l1NUM3OUlSZmZBdEt1NmJ0MmV3dXBJVnRlWGR2LVRnVVRlVlhHblMxSF9idUcwX0o3U1BERzFCYW1PU01ZV09fdjFjbFFF?oc=5 |
| news | 2026 FIFA World Cup: Favorites to Win and Dark Horses - Encyclopedia Britannica | https://news.google.com/rss/articles/CBMihgFBVV95cUxPRVZYYVRYcUI5cDRQTngwdEpTSnMxMlhKQ1ZDV25hU3J2b2ZFdjgyVDJaNW1vYkI4Vng2SVdvaTBieDR4VDhLRFdWT01kTTJsWXExMzVKVGhHYktSeTRyaEY2U3J5VV9Xb0tqWnlYU2hQT1ZXNllPeW0ta3UwcGIycHo4eEcwdw?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0180`
- Confidence: `0.3500`
- Edge: `-0.0015`
- Reasoning: The evidence suggests Norway is a live but long-shot contender: they appear to be in the 2026 World Cup field and possibly competitive in their group, with Erling Haaland referenced as a key squad factor. However, the supplied evidence consists mostly of odds/prediction headlines without concrete results, current outright prices, injuries, or bracket position. Major contenders such as France and Brazil are repeatedly highlighted, and Norway would likely need multiple upsets to win the tournament. The market price of 1.95% is broadly plausible for a strong outsider, so there is no clear edge.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.018,
  "market_probability": 0.0195,
  "edge": -0.0015,
  "confidence": 0.35,
  "reasoning": "The evidence suggests Norway is a live but long-shot contender: they appear to be in the 2026 World Cup field and possibly competitive in their group, with Erling Haaland referenced as a key squad factor. However, the supplied evidence consists mostly of odds/prediction headlines without concrete results, current outright prices, injuries, or bracket position. Major contenders such as France and Brazil are repeatedly highlighted, and Norway would likely need multiple upsets to win the tournament. The market price of 1.95% is broadly plausible for a strong outsider, so there is no clear edge.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Norway World Cup 2026 squad: Erling Haaland rested as sweeping changes made for top of the group clash vs F...",
      "url": "https://news.google.com/rss/articles/CBMiggFBVV95cUxNQ0FTY0NJUVRHNjhCQVZvX0tCSC15aWdfY2tRS2tCM2U2bUtsUGwyZTkwcGNVSkZnWFhyRWJTUjd3cmtuUDFvenFmQnIzY3VDQ2VtRWZZZWkxU041dTdEbGh3dkE1WjlVNVlmcFM2SGtsNlhkTzY3c0NNOUJOSmxRelZ3?oc=5",
      "summary": "Suggests Norway is competitive enough in the group to have a 'top of the group' clash and has star power with Haaland."
    },
    {
      "source": "news",
      "title": "Norway to win World Cup 2026 odds: Outright odds, top goalscorer and stage of elimination",
      "url": "https://news.google.com/rss/articles/CBMihwFBVV95cUxOR3p5MURmZDIwc3RZbXNadGE5aW0zZFhmdk1oaGdPZGZFbjc5TGFCeDMybHBTZldmZmZobHUtXzV3TE40Z2tsUkdmc1BQcXlURUVRN3VnZGRIbHdOYWcxek9nQXZrN3hTRE5SMC1JVUUxVm9PWF9rVWJIcHR6US1xLWNMZjFSckE?oc=5",
      "summary": "Indicates Norway is being covered in outright betting markets, consistent with being a plausible outsider rather than a no-hope team."
    },
    {
      "source": "news",
      "title": "World Cup Round of 16 picks, predictions: Best bets for every match, including Brazil-Norway",
     ...
```

## 12. Will Portugal win the 2026 FIFA World Cup?

- Top market ID: `558940`
- Condition ID: `0x4f3421fb2daf5cca7430ed8d8132463963081572d75434393a1808fdb8829fe8`
- YES/NO price: `0.0600` / `0.9400`
- Duration: `60622 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/273f1927-ce4f-4bd8-8ccb-c2f983e425b6.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558940`
- Selected condition: `0x4f3421fb2daf5cca7430ed8d8132463963081572d75434393a1808fdb8829fe8`
- Selected question: Will Portugal win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Portugal, 2026 FIFA World Cup, World Cup winner, Portugal national football team, 2026`
- Queries:
  - Portugal win 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup winner Portugal odds
  - Portugal national football team 2026 World Cup chances
  - Will Portugal win the 2026 FIFA World Cup
  - 2026 FIFA World Cup outright winner Portugal

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Portugal win 2026 FIFA World Cup prediction market | 10 | 27 | news:ok(25), reddit:ok(4) |
| 2026 FIFA World Cup winner Portugal odds | 10 | 18 | news:ok(15), reddit:ok(5) |
| Portugal national football team 2026 World Cup chances | 10 | 29 | news:ok(18), reddit:ok(12) |
| Will Portugal win the 2026 FIFA World Cup | 10 | 41 | news:ok(23), reddit:ok(20) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Portugal World Cup 2026 odds: Latest odds on Portugal to win the World Cup - Squawka | https://news.google.com/rss/articles/CBMihgFBVV95cUxPNHZleGtaeHdnTThqeW0zUkk0VUlqOFJhWk44RVJBb2ZKa2VFcGI3S2hfTFlhQkxBTWVrVV83aUI5ZGRvb1l5MzNiSFZ0YkVibVRpbGtEZmg5UjdZZmdEd2xzRkdjR3VHeFlXYmhkbl9veUJselk0Y0xNSk53czI2MzZsTC1Gdw?oc=5 |
| news | World Cup Final 2026: Winner Prediction, Odds & Picks - Squawka | https://news.google.com/rss/articles/CBMigAFBVV95cUxPckhjWjFOZS1TVS1BOUMtcnBOSlp0S0tZUUUxV29kTS1uTHh1M3JqVU1YRkc0VGUtUTdiS2xDYl9teFpRNm5rTXNKNFVSTjQycktNSER3c3JoSzJ1OVpqcnZNOUVCbnBQa252a3BsY2ZoOGdiLUF0WEtid3laWGZsWQ?oc=5 |
| news | 2026 World Cup Portugal predictions and preview: Team trading guide for 2026 soccer - AL.com | https://news.google.com/rss/articles/CBMiZ0FVX3lxTE03Ri1URkRyeWxBUm1BcUdxc2tPOXF6bnJQRk1fSDBIZnJXcEVBa2xodWgwMzNOSUw3X1pLckVPc2liSmNKanZHN0pfQk1UOXdTd0c2UGdUbVVCcEZmWEY5V3ZuMW5UTkE?oc=5 |
| news | Portugal vs Croatia World Cup 2026 R32 Predictions - Juvefc.com | https://news.google.com/rss/articles/CBMidEFVX3lxTFBCNVVaSXdLVUpnLUhDY1dpa3RuMllLQkFDRklCSDdQQ05ab3B2NTYwOGJFc1lDSlMwLU5XZXpSV25YaWs5SzB3NjFSbTZwS1FuZUZaX08wbXRfMjM3bGZwV2pNZlBZWkFINm9fbFRPblJQYkRV?oc=5 |
| news | World Cup 2026 R32 Portugal vs. Croatia Predictions and Picks - Total Football Analysis | https://news.google.com/rss/articles/CBMirgFBVV95cUxNZ05HMms2Qmh5Vk9BZkh6a3RycGR2OTdSNnRBTWNKQUtkRDRhc1gzaUF1RXVHOXItZFdFeFJpazNWcmNaUnd4NmpYa01OVTUyRG8xZTN2WnhlOUVwQmkxRkxzMFBsWUVFMFIwc2VLbEZKZktXdnJRNUQySi1VYUxROXBtaDZia2ZYU2NHQWsyNGVWR2JEVi1EWE5RcmRTLWJtQnFkZnYyODcxNFFFanc?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0550`
- Confidence: `0.4300`
- Edge: `-0.0035`
- Reasoning: Portugal appears to have advanced to the knockout stage and remains a credible contender, but the evidence does not show a clear advantage over the market price. They face Croatia in the Round of 32, did not win their group, and broader odds coverage still points to other teams such as France as stronger favorites. A roughly 5.5% title chance is close to the 5.85% market price, so the edge is too small and uncertain to trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.055,
  "market_probability": 0.0585,
  "edge": -0.0035,
  "confidence": 0.43,
  "reasoning": "Portugal appears to have advanced to the knockout stage and remains a credible contender, but the evidence does not show a clear advantage over the market price. They face Croatia in the Round of 32, did not win their group, and broader odds coverage still points to other teams such as France as stronger favorites. A roughly 5.5% title chance is close to the 5.85% market price, so the edge is too small and uncertain to trade.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "How And Where To Watch: Portugal vs Croatia in the Round of 32 of the 2026 FIFA World Cup",
      "url": "https://news.google.com/rss/articles/CBMi_AFBVV95cUxQczh3M0gxMm0zODFqM2l5UU50UTE1NlhJYnRkSnBLSUdjVy1aOHJ1U2xSSUR3dWl1bzRKa2JlN2xHVmZVSVUyMmdIUV9hdXhsUS1CVVRmZHo0dGk1ZW5OTVhYd1BYcFFCVjhEcGlzc1dYUmJXRThFUEZFMWhHaG95RTRzM2tkOE9qRmZuQnZNOGF3VHJaTUhzZXp6a1RzUVRNcEdUSl9rTUlZaXdlalJoOThVbWs5aUNhdXZXNEczNVNpLWxzR2JWcUpDY29oYWNFbkFPbnpocG10Y3N3VHdscE1fVE4ydzVjQy01dmNxbk0yQU1maEU1U0JqTDI?oc=5",
      "summary": "Portugal is still alive in the tournament and is scheduled to play Croatia in the Round of 32."
    },
    {
      "source": "news",
      "title": "Portugal World Cup 2026 odds: Latest odds on Portugal to win the World Cup",
      "url": "https://news.google.com/rss/articles/CBMihgFBVV95cUxPNHZleGtaeHdnTThqeW0zUkk0VUlqOFJhWk44RVJBb2ZKa2VFcGI3S2hfTFlhQkxBTWVrVV83aUI5ZGRvb1l5MzNiSFZ0YkVibVRpbGtEZmg5UjdZZmdEd2xzRkdjR3VHeFlXYmhkbl9veUJselk0Y0xNSk53czI2MzZsTC1Gdw?oc=5",
      "summary": "Portugal is being covered in outright World Cup odds markets, indicating they remain among relevant contenders."
    },
    {
      "source": "news",
      "title": "2026 World Cup Portugal predictions and preview: Team trading guide for 2026 soccer",
      "url": "https://news.google.com/rss/articles/CBMiZ0FVX3lxTE03Ri1URkRyeWxBUm1BcUdxc2tPOXF6bnJQRk1f...
```

## 13. Will France win the 2026 FIFA World Cup?

- Top market ID: `558936`
- Condition ID: `0x9b6fef249040fd17e9c107955b37ac2c3e923509b6b0ff01cc463a331ddeb894`
- YES/NO price: `0.3515` / `0.6485`
- Duration: `88954 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/018fb462-821c-4edf-b17d-f2f62efeda2b.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558936`
- Selected condition: `0x9b6fef249040fd17e9c107955b37ac2c3e923509b6b0ff01cc463a331ddeb894`
- Selected question: Will France win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `France, 2026 FIFA World Cup, World Cup winner, France national football team, 2026`
- Queries:
  - France win 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup winner France odds
  - France national team 2026 World Cup outright market
  - Will France win the 2026 FIFA World Cup
  - 2026 FIFA World Cup winner betting odds France

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| France win 2026 FIFA World Cup prediction market | 10 | 28 | news:ok(25), reddit:ok(5) |
| 2026 FIFA World Cup winner France odds | 10 | 19 | news:ok(15), reddit:ok(6) |
| France national team 2026 World Cup outright market | 10 | 15 | news:ok(15), reddit:ok(0) |
| Will France win the 2026 FIFA World Cup | 10 | 44 | news:ok(25), reddit:ok(20) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | World Cup Final 2026: Winner Prediction, Odds & Picks - Squawka | https://news.google.com/rss/articles/CBMigAFBVV95cUxPckhjWjFOZS1TVS1BOUMtcnBOSlp0S0tZUUUxV29kTS1uTHh1M3JqVU1YRkc0VGUtUTdiS2xDYl9teFpRNm5rTXNKNFVSTjQycktNSER3c3JoSzJ1OVpqcnZNOUVCbnBQa252a3BsY2ZoOGdiLUF0WEtid3laWGZsWQ?oc=5 |
| news | July 4, 2026: Round of 16 Paraguay vs France Prediction Market - Robinhood | https://news.google.com/rss/articles/CBMipwFBVV95cUxNTXp4WVpmQXpHc2N4bWF4M2FqUTE2aDdxUGl0Y1ptWWpjcFJ2V0hPTVVuNzZfNkM4RWFYR2dqeFdaODd2bzJxN2VIRmxwYzVjVVJFT1NUeDlrSWlqZ1NSUEhiZmdiYWxaV0xlTVhXWDBPY0FWaGIwc2M2S1p3d2RPNHZwUmR5SWkzMXpfZmJkZHNlZjc4MnQ1bXA4SHVNNFp3ZzREc3F1VQ?oc=5 |
| news | Mbappe's World Cup brace sends France past Sweden and crypto prediction markets into overdrive - Crypto Briefing | https://news.google.com/rss/articles/CBMiekFVX3lxTE1mdmFENHA1M0F6YlIzV1F6TFZKQ3Y3aVhkZFJJYkJPcXprM2ktSXU5RGpjam5DVzNQelZqS0VpRnEtT2tYZjNxNnNyRXc4c2lGOTRYR1BBNEl3Z1h6Zm9YWEpqV3cwT01VdkNoRi1tcVN1cXYtcjdBaXln?oc=5 |
| news | Mbappé leads France to 3-0 win over Sweden, ties Messi’s World Cup goal record - Crypto Briefing | https://news.google.com/rss/articles/CBMipgFBVV95cUxQVjUzdUxmWkJ6TzI0WDhBQkJwblZXSnhGUnRZZ2prSDBDd0l2Q0FWUWY4cFFXUFZFSGhLTnlEbXFLVkF3a0ZoSTh4dFZCc25jZUpnbUR6Znk1YW03alpuNkZTZTRQem54c2hnRGhoUFFpN0xsNExhTkRRNHNWN3owSUVDaV9TNDJkU2cwYW1qWkZmR1M0aVdmdmpLcjJVN0FHSTlUX3pB?oc=5 |
| news | France World Cup 2026 odds: Les Bleus’ red hot form sees them backed into favourites - Squawka | https://news.google.com/rss/articles/CBMigwFBVV95cUxNS3hheEFzQWVMSmJad2pvbkhXYmZIMGpWYmMzS2RUMTNfUW05NzNlMEVqSkpHUlFGNDhnU2N0aEl1SGJ6T1RFaDVUR3Zvb015SXpNODV0OXdXcHBDb2ZfcEZMVy0ycUN3a0RJNXBkYkJJTWVrNmdJbWNtckhHdUpQRkN0WQ?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.3400`
- Confidence: `0.5500`
- Edge: `-0.0115`
- Reasoning: France appears to be the current leading contender: multiple odds-focused sources describe them as favorites, and recent reports indicate they advanced past Sweden in the knockout stage with Mbappe in strong form. However, a 35.15% market price is already very high for any single team in a World Cup knockout bracket, where variance, injuries, red cards, penalties, and elite remaining opponents matter. The available evidence mostly confirms France are favorites rather than showing a clear mispricing. Estimated fair probability is close to market, so no trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.34,
  "market_probability": 0.3515,
  "edge": -0.0115,
  "confidence": 0.55,
  "reasoning": "France appears to be the current leading contender: multiple odds-focused sources describe them as favorites, and recent reports indicate they advanced past Sweden in the knockout stage with Mbappe in strong form. However, a 35.15% market price is already very high for any single team in a World Cup knockout bracket, where variance, injuries, red cards, penalties, and elite remaining opponents matter. The available evidence mostly confirms France are favorites rather than showing a clear mispricing. Estimated fair probability is close to market, so no trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "2026 World Cup Odds: France Strengthens Grip As Favorites; USA Rises - FOX Sports",
      "url": "https://news.google.com/rss/articles/CBMieEFVX3lxTE1mZHhGU0hWQmRpVVU0UUlEYmduSkxhVk94dGg5eEctenMzUjlHblB6TzBrLVBIUUwtZjk0UHJsVkVlVk5jUkpmSWlHTEtjWXV3T3EwR0IwT3dxSTVFYmtkclotWURpQXpOVVNvdnJRcllpNEFqbTMzOA?oc=5",
      "summary": "Reports France has strengthened its position as the betting favorite for the 2026 World Cup."
    },
    {
      "source": "news",
      "title": "Mbappe's World Cup brace sends France past Sweden and crypto prediction markets into overdrive - Crypto Briefing",
      "url": "https://news.google.com/rss/articles/CBMiekFVX3lxTE1mdmFENHA1M0F6YlIzV1F6TFZKQ3Y3aVhkZFJJYkJPcXprM2ktSXU5RGpjam5DVzNQelZqS0VpRnEtT2tYZjNxNnNyRXc4c2lGOTRYR1BBNEl3Z1h6Zm9YWEpqV3cwT01VdkNoRi1tcVN1cXYtcjdBaXln?oc=5",
      "summary": "Suggests France advanced past Sweden in the knockout round, with Mbappe scoring twice, improving France's title chances."
    },
    {
      "source": "news",
      "title": "France World Cup 2026 odds: Les Bleus’ red hot form sees them backed into favourites - Squawka",
      "url": "https://news.google.com/rss/articles/CBMigwFBVV95cUxNS3hheEFzQWVMSmJad2pvbkhXYmZIMGpWYmMz...
```

## 14. Will Algeria win the 2026 FIFA World Cup?

- Top market ID: `558969`
- Condition ID: `0x5a59d269c2b5108cd2f64c624e46ee2c8b5cfd88b882582565f927918315b6aa`
- YES/NO price: `0.0005` / `0.9995`
- Duration: `63920 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/190beb22-83ef-4445-924a-f544b2dace7a.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558969`
- Selected condition: `0x5a59d269c2b5108cd2f64c624e46ee2c8b5cfd88b882582565f927918315b6aa`
- Selected question: Will Algeria win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Algeria, 2026 FIFA World Cup, World Cup winner, Algeria national football team, 2026 World Cup`
- Queries:
  - Algeria 2026 FIFA World Cup winner prediction market
  - Will Algeria win the 2026 FIFA World Cup odds
  - 2026 FIFA World Cup winner Algeria odds
  - Algeria national football team 2026 World Cup qualification
  - 2026 World Cup outright winner market Algeria

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Algeria 2026 FIFA World Cup winner prediction market | 10 | 15 | news:ok(15), reddit:ok(0) |
| Will Algeria win the 2026 FIFA World Cup odds | 10 | 17 | news:ok(15), reddit:ok(2) |
| 2026 FIFA World Cup winner Algeria odds | 10 | 15 | news:ok(15), reddit:ok(0) |
| Algeria national football team 2026 World Cup qualification | 10 | 22 | news:ok(15), reddit:ok(7) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | July 2, 2026: Switzerland vs Algeria: Second Half Winner Soccer Prediction Market - Robinhood | https://news.google.com/rss/articles/CBMitgFBVV95cUxOX21ZMWZqNm1udHQ3Zm1MTW9mM2JfYUFMVDZZNHM1ZEZZT2lXaThtX3JvY1RGMXE2Q0FsLVJBNFhGeEhmclY5S2U5Y3VISFdnVVk1WmNQemp3cm4zcVhjeDdDN3pMcFRBNzJGMzhGX3BIZm4tTUhhZXdrTEhkWmF4SS1GYUNDbXh5OVRocUpUQ3MzLVYwX0VKTHRSYXlyY2ZWR1Rhc3ViVFl0REFPMFNUOF8xb25tZw?oc=5 |
| news | Argentina VS Algeria Prediction & Best Bets \| FIFA World Cup 2026 Group J Betting Picks ⚽ Usma Vs Zamalek (Ydrx2YdPP0) -... | https://news.google.com/rss/articles/CBMiW0FVX3lxTE1kbG13YXRUTDlBaHhONV9VU3dKZGN3VDR3WDY0TDRrS0FKcmVZWUk1QXppSExwbG1BM2Y1Nl9hM0xwUFZNal9Xa2h4dmplY1gyb3h5UnBWdVZ2eXM?oc=5 |
| news | World Cup 2026 R32 Switzerland vs. Algeria Prediction: Knockout Preview & Best Bets - Yahoo Sports | https://news.google.com/rss/articles/CBMihgFBVV95cUxQcy1rRjdyejNyMkI5UFljV3RYemxncFhLRzBpeEpjS2djdDZlMFZPcFV4dTZvWFhyQzlHOTYtcUowMzdPWFBCd0NuVXFYTVE2WjhWd3dmVERGemM5OS1FVUY5bE03a1g4ZHZ3VTZOZmIzbU8tT2w2RHA1cjJmVFJlMGVYTHItQQ?oc=5 |
| news | Algeria World Cup 2026 odds: Latest odds on Algeria to win the World Cup - Squawka | https://news.google.com/rss/articles/CBMifkFVX3lxTE1YUkQzZDFPM2JKa3hySGV0WExVeGpNLTlWVF9xeElRTDdtckZXVV9lclV3eU1peDE4OElvSTlMbGxCZEpOWlBkeURDNkNHbHdLenQ3SU1PX2o3UUNzTV9iaUZnWEY0djNZTkF2UjNMbXptQ1FCM05IYzVzQXVaQQ?oc=5 |
| news | July 2, 2026: Round of 32 Switzerland vs Algeria Prediction Market - Robinhood | https://news.google.com/rss/articles/CBMirAFBVV95cUxQNmlaUzczRmNndzJ6RWwzMTByTHZBRGpjT0haMVZieTBJNzNFVl9Ob0ZpZVdad1lCWU0yWjJNZU5TZ0h5ZkxPd1ZaanMxSnk5am9iQlF4NTF1MG1vRENyTG1HelNoV2lwcG9lMHU1SnNCczNTckpQeFNvNGtHWXVEQW9jYXV0cnJDcHBRQ2dhUUpLOEpCN2ktaGpDQ2FMdGhUS00zOHl4YU1Hdy0t?oc=5 |

### LLM Decision
- Action: `BuyYes`
- Probability YES: `0.0020`
- Confidence: `0.4500`
- Edge: `0.0015`
- Reasoning: The evidence indicates Algeria has reached the 2026 World Cup knockout stage, which makes a 0.05% market-implied chance look too low. However, Algeria appears to be a major longshot: they are facing Switzerland in the Round of 32, are not discussed among leading contenders, and power-ranking/odds-style sources focus on teams such as Argentina, France, Germany, and others. A rough conditional estimate for a lower-tier knockout team is around 0.2%, above the market but still very unlikely overall. Confidence is limited because many supplied links are betting previews or low-quality syndicated items rather than direct outright odds.

LLM raw output excerpt:

```json
{
  "action": "buy_yes",
  "probability": 0.002,
  "market_probability": 0.0005,
  "edge": 0.0015,
  "confidence": 0.45,
  "reasoning": "The evidence indicates Algeria has reached the 2026 World Cup knockout stage, which makes a 0.05% market-implied chance look too low. However, Algeria appears to be a major longshot: they are facing Switzerland in the Round of 32, are not discussed among leading contenders, and power-ranking/odds-style sources focus on teams such as Argentina, France, Germany, and others. A rough conditional estimate for a lower-tier knockout team is around 0.2%, above the market but still very unlikely overall. Confidence is limited because many supplied links are betting previews or low-quality syndicated items rather than direct outright odds.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Late drama sends Austria and Algeria into World Cup knockouts to break Iran hearts",
      "url": "https://news.google.com/rss/articles/CBMimwFBVV95cUxQYzlBTXlaNGJkeEZialNrdV9IOTVnSGY3TGJ4OU5feDFSTlNIaU40VjUzY3VGRnZxTXQ4d3dILTRUSG9POWZ2VG5NTzd6ZDFXNUdpZWwyaDc5djYxdG1oakRqS2szdnE3aEtXN0h5TWllMk4xbU8xSE1Vc0tSMXFvQjJ3RmcxNC1OYzl0MmowTGtlZkV3UU05TW9ZOA?oc=5",
      "summary": "The Guardian headline says Algeria advanced to the World Cup knockouts, meaning they remain alive and have cleared the group stage."
    },
    {
      "source": "news",
      "title": "Algeria advances to World Cup Round of 32 as crypto prediction markets and FIFA's Kraken deal collide",
      "url": "https://news.google.com/rss/articles/CBMie0FVX3lxTE5mV0ZWME4wX0JKZ1ZmbEgybUpkeE5CWEh5cGFkbDQ2bGdqNlF4cXdvcFprNnU4QU5YR0pVVTgyR1dlcFNJanhaVGZPZk9mVXFFYzkxdUw5QzUxQmFkLUthbzh6N1RiVlpBS2dOdThfalcwVjVGekQ2ZVVxVQ?oc=5",
      "summary": "Reports Algeria reached the Round of 32, supporting a nonzero and higher-than-pre-tournament chance."
    },
    {
      "source": "news",
      "title": "Switzerland vs Algeria FIFA World Cup 2026 Preview: Everything you need to know",
...
```

## 15. Will Colombia win the 2026 FIFA World Cup?

- Top market ID: `558947`
- Condition ID: `0xe99cc59f32b10d23acf196d1a0e8264ea30fca198428acadd3464b06ff60e771`
- YES/NO price: `0.0245` / `0.9755`
- Duration: `69107 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/be23ef8f-3fa9-4ad0-99c9-74cc82d7f5c3.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558947`
- Selected condition: `0xe99cc59f32b10d23acf196d1a0e8264ea30fca198428acadd3464b06ff60e771`
- Selected question: Will Colombia win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Colombia, 2026 FIFA World Cup, FIFA World Cup winner, Colombia national football team, 2026 World Cup`
- Queries:
  - Colombia 2026 FIFA World Cup odds
  - Colombia to win 2026 World Cup prediction market
  - 2026 FIFA World Cup winner odds Colombia
  - Colombia national football team 2026 World Cup qualification
  - FIFA World Cup 2026 outright winner Colombia

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Colombia 2026 FIFA World Cup odds | 10 | 32 | news:ok(15), reddit:ok(18) |
| Colombia to win 2026 World Cup prediction market | 10 | 16 | news:ok(15), reddit:ok(1) |
| 2026 FIFA World Cup winner odds Colombia | 10 | 15 | news:ok(15), reddit:ok(0) |
| Colombia national football team 2026 World Cup qualification | 10 | 31 | news:ok(15), reddit:ok(16) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Colombia vs Ghana FIFA World Cup 2026 Preview: Everything you need to know - Goal.com | https://news.google.com/rss/articles/CBMijAFBVV95cUxOaWlRdUpTLWdIWjBkOFhRVExHaHNqdnBXYlo1VDJ3T1NRQlg5Ry1fY1ozVzloRUhMM3c2d1hBMWliV2RQRTdXVFZLYW9WR0UyOG1WTXdEaFZhcFVyb2RXNHp3Q19mVHpqb01YT1hka3BkMTMzaEgtVW5XbEg4amIwUzJYdWtlT3ZjR0pjSw?oc=5 |
| news | Opening odds for Colombia vs. Ghana in the 2026 FIFA World Cup Round of 32 - DraftKings Network | https://news.google.com/rss/articles/CBMiugFBVV95cUxQWU1acWNOSjJnNENjNEEyT2VSVjhNTEMwbWZNQW02UEJXbnJ1YUJmcVZsMndiWW9IS01Kc01sSU9OU2dyenJldDVrcVJ5NHc4WDZEX0xrdVhFZGxkUHR3d1BraFVsTXVtdkFFSnA5M1VUbnBGS1BtLUdRbFU4TXZuckF2YkVzMjNuX2NycHFzeFZlVEpzNzNRWThOV2lBeFptSV9qTDdVVTlxWTBRQ01uU2ZaQW1naHNzdWc?oc=5 |
| news | 2026 FIFA Men's World Cup: How Colombia made the Round of 32 - The New York Times | https://news.google.com/rss/articles/CBMiugFBVV95cUxNaWNEWmFrMDlUcmRkNWpGWTQ1bENlcmRMSTJQWWlYN2QyTVNBeGlnUFdzYmZRUnNhV3hQanoxY2E4R0hRemJubkV4QUpQYnJQNW5uMjRyazlvNjl5aUNQTHNUN1BZTUY2LUlSODVSeUxvSDY1N3BXcFp3YWdIbXl5LUxrd1VHR0ZnSDk3UDRPUHJvTjBiMXVKd2p3UF9OVG1BUENNMlc2VjlaM2xvajQ4RGIzYWhYZ0lMNVE?oc=5 |
| news | Colombia World Cup 2026 odds: Latest odds on Colombia to win the World Cup - Squawka | https://news.google.com/rss/articles/CBMif0FVX3lxTE1iejhSVEc2dkE2TVVMZ3Vic2tWV195MWRZX1phS3liRldEVjBTRnItcEtxZGlzSFZxeGV3Wm9lY215SFJjREdiX09mcEdqbm9Jd2F0TEVfUFZtNlQwZmJwX3R2b2lybGtCSmpGa3RiYWRsZGFJS1RZLXExLTJudW8?oc=5 |
| news | Who will win the World Cup 2026? Latest odds, favorites, predictions and FIFA rankings - Bergen Record | https://news.google.com/rss/articles/CBMi1gFBVV95cUxOamxCSmpFd292MWJsSGktejlmZG1aYm1ranM4T2NnRzdVUVBFQWItcVNWd1E4SkVreDRnelBtN0o0bGMwTkFGV3RuUzdPcmd1SjNiMmpoT1Q1a1k4UWFfeUpMcGtkSXBQU1JfRUl1VW9JNVdxcW8yTExaSE1pQUFrQTVuc0NQWUt5RWxhWWNhZVFyUGsxck9BSWZmSUVEbm9aemFsQlpWczdoMGtMS2lyVFowVUhFVUZTUDUzeXpEYU5kSGwzWUNfYlhnMVVWX1lsQm44QmR3?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0320`
- Confidence: `0.4200`
- Edge: `0.0075`
- Reasoning: Colombia appears to have advanced strongly, reportedly clinching its group and drawing Ghana in the Round of 32, which improves its tournament position versus pre-tournament odds. Several articles frame Colombia as a legitimate or rising contender. However, the World Cup is still a multi-round knockout path with stronger consensus favorites such as France, England, Brazil, Argentina, Spain, and Portugal likely ahead of Colombia. The market price of 2.45% is plausible; my estimate is modestly higher around 3.2%, but the edge is small and the evidence is mostly headline-level, so no trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.032,
  "market_probability": 0.0245,
  "edge": 0.0075,
  "confidence": 0.42,
  "reasoning": "Colombia appears to have advanced strongly, reportedly clinching its group and drawing Ghana in the Round of 32, which improves its tournament position versus pre-tournament odds. Several articles frame Colombia as a legitimate or rising contender. However, the World Cup is still a multi-round knockout path with stronger consensus favorites such as France, England, Brazil, Argentina, Spain, and Portugal likely ahead of Colombia. The market price of 2.45% is plausible; my estimate is modestly higher around 3.2%, but the edge is small and the evidence is mostly headline-level, so no trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "2026 World Cup Odds: England, Colombia Clinch Groups",
      "url": "https://news.google.com/rss/articles/CBMifkFVX3lxTE14ZENnYmRVMm9VYnRCbjBRcnVaRU1uVHJkMUJ5UHZIZ2ZTWE9VQjFWN2VhdXh6a3UwUEE3eXhBME9TUFFlWncyMTMwb1hhd3hBMzBkZEIwZ0ZoS3p0MkU4dTZteU9Ob3g3Q3h1bzFtYWpaVWZNX2hDRms4R3BNZ9IBfkFVX3lxTFBfcUlWMmxNVEctbWQzSlc1SFBESXRDWFUwcVVwNXpaNWgydGV3U0hQd0FfbEpGc2dzXzJmbEVDbUs4TXZFelVrOHBHZDQ2MWxZLUw3cGlRQVZsR3RXVGs3eUlBcTJTMzBnNTQ3ZXNFbTVYSTlhVkdQUVE2THdWUQ?oc=5",
      "summary": "Headline indicates Colombia won or clinched its group, implying a favorable current tournament position."
    },
    {
      "source": "news",
      "title": "Colombia Emerges As Major World Cup 2026 Title Contender",
      "url": "https://news.google.com/rss/articles/CBMid0FVX3lxTFBVcFNRZjFxcHhIckIxN2ZUaEdjVWdId2d2bGRYZVV5dXZjMlR5VzVKRXFUV25DN01BdVFBbHRqdEItbTBvM24wQWN6QjNkS2hFTmFuT0xTSVl4MXRwb0N3RU5Edm83TnFpck91ZDNRZk9aVnhvRzJn?oc=5",
      "summary": "Frames Colombia as a rising title contender, supporting a probability above longshot levels."
    },
    {
      "source": "news",
      "title": "Colombia’s path at the FIFA World Cup 2026: bracket and potential matchups",
      "url": "http...
```

## 16. Will Ghana win the 2026 FIFA World Cup?

- Top market ID: `558967`
- Condition ID: `0x881a3ffa618b6ae0ab95a5637e310afb1afc2d99c921bfe3235b15eccfce0344`
- YES/NO price: `0.0005` / `0.9995`
- Duration: `64687 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/2262ec1d-a3fa-4afa-84b4-c8a2122d2e16.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558967`
- Selected condition: `0x881a3ffa618b6ae0ab95a5637e310afb1afc2d99c921bfe3235b15eccfce0344`
- Selected question: Will Ghana win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Ghana, 2026 FIFA World Cup, FIFA World Cup winner, Ghana national football team, 2026 World Cup`
- Queries:
  - Ghana 2026 FIFA World Cup winner prediction market
  - Will Ghana win the 2026 FIFA World Cup odds
  - 2026 FIFA World Cup winner Ghana odds
  - Ghana national team 2026 World Cup futures
  - FIFA World Cup 2026 outright winner Ghana

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Ghana 2026 FIFA World Cup winner prediction market | 10 | 15 | news:ok(15), reddit:ok(0) |
| Will Ghana win the 2026 FIFA World Cup odds | 10 | 16 | news:ok(15), reddit:ok(1) |
| 2026 FIFA World Cup winner Ghana odds | 10 | 16 | news:ok(15), reddit:ok(1) |
| Ghana national team 2026 World Cup futures | 10 | 15 | news:ok(15), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | July 3, 2026: Round of 32 Colombia vs Ghana Soccer Prediction Market - Robinhood | https://news.google.com/rss/articles/CBMipgFBVV95cUxNakNURGYwZ0g2VFNfNG41Z1djWjEzQmlXeFpSNExTZURRekg3bWxaWGp2d3E5VTd3NWdvVzBtZFlja3Q0Vk5qUzhiWENrX3lIYmRuZGxiaDRYWUNiYlg0bXRnRUZfa1FjbVdUeTJad19oZDVleU0xcTNxXzRLVkxjb2lsbEpWbmZ4X2hiQUlaT2xDOWQ3LWNaWWM3WkdPUWp1RnVvdjZn?oc=5 |
| news | Croatia vs Ghana World Cup match sparks crypto prediction market activity - Crypto Briefing | https://news.google.com/rss/articles/CBMihgFBVV95cUxPQXdTcVZLbmRLUDNDZjRlbktNSXdQS3VPWUhQNDF4eDRLN2FPZzMxc2YxQTFsU3Y2Sk9EaXZqaktoTlBkQ2VzVF9OemxJNG0zUXdqNmlNUWhlMlNzdERtTDZ4VWVaNzR6bUlSWFFmel9ncmZQbXlNQldCUGE1NTFiVmRmSGh6UQ?oc=5 |
| news | Croatia vs Ghana World Cup match sparks $500K in crypto prediction market volume - Crypto Briefing | https://news.google.com/rss/articles/CBMihgFBVV95cUxPNml1MENNWkhFNThmbmNMVmtKTWl4NWN6WFZPODNQNVJoXzhwbzBLSHc2ZXpvS2tXazBfMWQzSXJuR2hfY1pNS3hNbTE3bS00WUFnZk4xT08tYkhxUmtmRjFfeFlua205UXVJVzAtZndkN3Zzclh6WVI5SVkyajBCa290Wlc1UQ?oc=5 |
| news | World Cup Top Prediction Market Trades for Games on Saturday, June 27, 2026 - Lineups | https://news.google.com/rss/articles/CBMiqgFBVV95cUxObU9mNlVMNWFpNll3VFdfZ1d5RTdlMnRrd1BaNmhHZ3hPNW1QeGt2VkowT2I0WlNfWDBNeVVaMWFTdmtHaGlGVkdCNWpNNXRkODZaZHJiYk1nQnhnVWNfbFFJT1N2UWhqWVZZZURfRHFwVGZnbWRkRnVQcHJpSUxiNUdKamNKMEN0WFNLWmZwVkRuc05IcG9uejJuQTRxQXFBRUNPa2V0bHAtQQ?oc=5 |
| news | 2026 World Cup bracket: Full Round of 32 matchups and preview - AL.com | https://news.google.com/rss/articles/CBMiX0FVX3lxTE9Oc3NEMXN1SUJQZjF1YjU2d0VTRVp4ODJ4M0hNNjBmTFB0YUZOcmlOTzlHRmV0RUlUMy1mVU83M2Z3UjdTbWFHSC1td0lvN2pyRjVyZ2lWRzYyWHdBNWFj?oc=5 |

### LLM Decision
- Action: `BuyYes`
- Probability YES: `0.0045`
- Confidence: `0.4500`
- Edge: `0.0030`
- Reasoning: The evidence indicates Ghana is still alive in the 2026 World Cup and has reached the Round of 32, which makes a 0.15% market-implied title chance look low. However, Ghana appears to be a long-shot knockout team rather than a serious favorite, with coverage focused on matchup odds against Colombia and broader futures markets favoring teams such as France and other top-ranked nations. A reasonable estimate is around 0.45%, implying positive but highly uncertain edge.

LLM raw output excerpt:

```json
{
  "action": "buy_yes",
  "probability": 0.0045,
  "market_probability": 0.0015,
  "edge": 0.003,
  "confidence": 0.45,
  "reasoning": "The evidence indicates Ghana is still alive in the 2026 World Cup and has reached the Round of 32, which makes a 0.15% market-implied title chance look low. However, Ghana appears to be a long-shot knockout team rather than a serious favorite, with coverage focused on matchup odds against Colombia and broader futures markets favoring teams such as France and other top-ranked nations. A reasonable estimate is around 0.45%, implying positive but highly uncertain edge.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Colombia vs. Ghana odds, lines, predictions: 2026 World Cup Round of 32 picks from proven soccer expert - SportsLine",
      "url": "https://news.google.com/rss/articles/CBMi0gFBVV95cUxOdFZhTEdPcVBiSUxmRmQ1Wjl2ZzFIR1I5aWdUNlRaZVg2V0dpclNnTm9fUFJEZkY1M1ZKWjNTNWt2N1paVnctZzBXZEk2NjJMeGIwT0kxTTJkcDZSM194NGh1MW90bVZiTjE1MWVUVG1mRFZtLU5GLUFFWFRETW9YSmhncHVrZXhHcU14Mm5Jel9UTVR0TUF6VWdsc1k0d1gwZDFHTW85MGVKRkJYMlY1OFZQY3ZmejNNQTY3Y1MyLW9ocWhiUy05Wm9DMnRsaUNLTGc?oc=5",
      "summary": "Ghana is listed in a Round of 32 matchup against Colombia, implying Ghana has advanced to the knockout stage and remains eligible to win the tournament."
    },
    {
      "source": "news",
      "title": "World Cup 2026 bracket and knockout fixtures - who's facing who in the last 32 and route to final - Sky Sports",
      "url": "https://news.google.com/rss/articles/CBMi4wFBVV95cUxQT19ocmJUWUVZaUEzcVViay1mMlJvdEd5R0hCaFdEVG5NRzFNQUE0VkhhQXJRNjJCZXZiTmVGZUM0ZUFuYVV5RFMyOTExM2xYeC03YXRqTzhQajhWcWlCTHdKMnpRSFFMbUpBN1NvUGlfdDJGLU5KV1F1Ql9JWUgyR0xSZS10VGdxalNhaXUxQXliYk1FWmV5Tm1qdy1VRDZTWDYwSjhVM05PS1NOWUJmbDZiZFQ3bmlNdENuV04yV0JFVzdDaUVnWDdVcERtU05VUlNoVFJlRFNVejJxUVFMOEx5WQ?oc=5",
      "summary": "A reported Round of 32 bracket provides context that Ghana is in the knockout phase rather than eliminated."
    },
    {
     ...
```

## 17. Will Australia win the 2026 FIFA World Cup?

- Top market ID: `558958`
- Condition ID: `0x098e2be3df8ab529940c567819f8ef007cf007820e9d627642a5bbfaa42af372`
- YES/NO price: `0.0015` / `0.9985`
- Duration: `59448 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/72d1c7e4-9bc2-453e-a1ab-7b31d07c91e6.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558958`
- Selected condition: `0x098e2be3df8ab529940c567819f8ef007cf007820e9d627642a5bbfaa42af372`
- Selected question: Will Australia win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Australia, 2026 FIFA World Cup, FIFA World Cup winner, Australia national football team, 2026 World Cup odds`
- Queries:
  - Australia 2026 FIFA World Cup winner odds
  - Will Australia win the 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup outright winner Australia
  - Australia national team 2026 World Cup chances

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Australia 2026 FIFA World Cup winner odds | 10 | 19 | news:ok(15), reddit:ok(4) |
| Will Australia win the 2026 FIFA World Cup prediction market | 10 | 17 | news:ok(15), reddit:ok(2) |
| 2026 FIFA World Cup outright winner Australia | 10 | 15 | news:ok(15), reddit:ok(0) |
| Australia national team 2026 World Cup chances | 10 | 35 | news:ok(24), reddit:ok(12) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | 2026 FIFA Men's World Cup: How Australia made the Round of 32 - The Athletic - The New York Times | https://news.google.com/rss/articles/CBMiuwFBVV95cUxNRVhPSF93T0Y4NVFjZ1RrdHAyRGJOY0ttNzlZaTlxYmRqRXdkaTh0S3lwaW5qSzI3Z1o1VkQya3B5QlM1N2doZmM0ZkdXTUl0VHNUZ2NIYS1hRlpZS3BLV1ZyaEZSVnVyLU1yLWlPZmpSUnNJRHFlUUZZLXZRSmU3UTJGWUVudHdKN0EtWWdZeVI1OGtZN2tNdTkxMU41QTRtWXlrdUdHa0FPNk1YV1hfNVYwblF0OXQ1OF84?oc=5 |
| news | Opening odds for Australia vs. Egypt in the 2026 FIFA World Cup Round of 32 - DraftKings Network | https://news.google.com/rss/articles/CBMiuwFBVV95cUxPOElBcHBqU1gwLXhOMV9JWnpZT1h3dnpaenp5YkU0c3dIc1V4RnVUMGlEOU1oNms2dWNaWDJJczV4UW11NnZHUTRxWDNnanBrTjNrZ085NnNDekxEVm5mQTlJQXY5RVhjeEhrNjM5X0d3c05FTS05X19sUldlbFpRRTFsM3prZFpfU0tNZWluNXdsdkU4Yi1OSFcwZmFvOGZWeFBUbktPbkZJc21icThNVXRXTFFVcDlqd2xv?oc=5 |
| news | 2026 World Cup Odds: France Strengthens Grip As Favorites; USA Rises - FOX Sports | https://news.google.com/rss/articles/CBMieEFVX3lxTE1mZHhGU0hWQmRpVVU0UUlEYmduSkxhVk94dGg5eEctenMzUjlHblB6TzBrLVBIUUwtZjk0UHJsVkVlVk5jUkpmSWlHTEtjWXV3T3EwR0IwT3dxSTVFYmtkclotWURpQXpOVVNvdnJRcllpNEFqbTMzOA?oc=5 |
| news | 2026 FIFA Men's World Cup: How Turkey missed the Round of 32 - The New York Times | https://news.google.com/rss/articles/CBMitwFBVV95cUxPaFNUTUQ5LVBmNUxIWjEzUVZrdXBmSTlKRTg3U2E2MXVTR0NsU1ZTV2VPUHVfZ1ZqVHh2bmZUWGd3RmZESjZIbml5dmRja3lPM0dndzNmQm45djNQN2ptS2pRa1M2YUMyMlJuUWpNT2ppQlRESEg4NksxLVp6MFVSa3VmOTJPQWJpdy0ySi1rbjJ3VUhHR1dBWHNDODFZMlE1T0lKQUpNUmRiQzZzbmFES3E3LWEtZjg?oc=5 |
| news | 2026 World Cup Odds: USA Win Over AUS 'Good For America' But 'Bad For Books' - FOX Sports | https://news.google.com/rss/articles/CBMisAFBVV95cUxNZHI3NmFIMDFhNDRWQzNWaXY1dW9KYkg3SENkdmZLempzTUYwLW1HTTY4RjJOQ2NWNEdtM0cwMWRjWXFZUGFoR1FCRlpWYWdfMFhsZDY4cVRHUXk2bGxZVGd4MENSYkc0RlprX2hncDhVTGhyRGFfNnV6bXZjZVA3ZXpxanRkLXB0Z2pqUDlaNWFQNTdoVzFXSEh4eTg5M2QwalB0U2dkbWlvdGxHR3Rvcg?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0012`
- Confidence: `0.3600`
- Edge: `-0.0003`
- Reasoning: Australia appears to still be alive and has reached at least the Round of 32, which gives it a nonzero chance. However, there is no strong evidence that Australia is rated anywhere near the top contenders, while multiple odds/power-ranking sources emphasize France, Argentina, and other major teams as favorites. A 0.15% market price is very low but plausible for a long-shot team needing to win five knockout matches. The estimated edge is small and evidence is indirect, so no_trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.0012,
  "market_probability": 0.0015,
  "edge": -0.0003,
  "confidence": 0.36,
  "reasoning": "Australia appears to still be alive and has reached at least the Round of 32, which gives it a nonzero chance. However, there is no strong evidence that Australia is rated anywhere near the top contenders, while multiple odds/power-ranking sources emphasize France, Argentina, and other major teams as favorites. A 0.15% market price is very low but plausible for a long-shot team needing to win five knockout matches. The estimated edge is small and evidence is indirect, so no_trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "How to get Australia vs Egypt tickets: World Cup prices, Round of 32 fixture information, last-minute sales & more",
      "url": "https://news.google.com/rss/articles/CBMijgFBVV95cUxOeFJQRmYxVnVzdTFKb1dqcTV4Tm1lRUM4aEZUUDgwckF3M1JxZzRFTms4T18wbVczVFRoRGVnWXJYanZTbERMWEtsQ3BOUUhxaDFJY0pwMmltSVczcmdHUGNaU2hkeDRxMDR4R2ZMcmhHTHduV3pWQ1dmOVRDNW9Ca1VOamM2NVlOT3hvNVB3?oc=5",
      "summary": "Indicates Australia has advanced to a Round of 32 match against Egypt, so it remains in contention."
    },
    {
      "source": "news",
      "title": "July 3, 2026: Round of 32 Australia vs Egypt Soccer Prediction Market",
      "url": "https://news.google.com/rss/articles/CBMipwFBVV95cUxONVhnRlhnNWhGUTZtSFROWkc0a3FOVUQtbzhrbDlsazdjVDBmUTdCQ3FMTUFodTdTODRNalhLcWxYQmFxaXpqa0tXVDRfNndIUEJZNU00ckkwSVQzVXJpLWwwQzB6a3FsN1BOOWFWRWM3NGhURTc1UFB0ZmwtQm9yVVlWRUVXcHF3V000RGJzWjRMYmVRWHZrSzRIdXRyYjNFRV9DYW5rOA?oc=5",
      "summary": "A prediction market exists for Australia’s Round of 32 match, supporting that Australia is still active in the tournament."
    },
    {
      "source": "news",
      "title": "USA World Cup Odds & Betting Guide After Australia Win",
      "url": "https://news.google.com/rss/articles/CBMif0FVX3lxTE9TWGEzbVRhYkdSSkt1VXVhcHFBOTZrQXlWVjlTWkFUbGtwdXlTOUI2NGgzcjVPVG...
```

## 18. Will Switzerland win the 2026 FIFA World Cup?

- Top market ID: `558974`
- Condition ID: `0x3a26ca6425e2d98f14935670bc22cdb0744defc6f6d83c65f8c413a921c5c70c`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `80023 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/041e0c01-a916-47a0-95e8-425653db2f16.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558974`
- Selected condition: `0x3a26ca6425e2d98f14935670bc22cdb0744defc6f6d83c65f8c413a921c5c70c`
- Selected question: Will Switzerland win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Switzerland, 2026 FIFA World Cup, FIFA World Cup winner, Switzerland national football team, 2026 World Cup`
- Queries:
  - Switzerland 2026 FIFA World Cup winner prediction market
  - Will Switzerland win the 2026 FIFA World Cup odds
  - 2026 FIFA World Cup winner Switzerland odds
  - Switzerland national football team 2026 World Cup betting odds
  - FIFA World Cup 2026 outright winner Switzerland

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Switzerland 2026 FIFA World Cup winner prediction market | 10 | 15 | news:ok(15), reddit:ok(0) |
| Will Switzerland win the 2026 FIFA World Cup odds | 10 | 21 | news:ok(25), reddit:ok(1) |
| 2026 FIFA World Cup winner Switzerland odds | 10 | 26 | news:ok(25), reddit:ok(1) |
| Switzerland national football team 2026 World Cup betting odds | 10 | 15 | news:ok(15), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | July 2, 2026: Switzerland vs Algeria: Second Half Winner Soccer Prediction Market - Robinhood | https://news.google.com/rss/articles/CBMitgFBVV95cUxOX21ZMWZqNm1udHQ3Zm1MTW9mM2JfYUFMVDZZNHM1ZEZZT2lXaThtX3JvY1RGMXE2Q0FsLVJBNFhGeEhmclY5S2U5Y3VISFdnVVk1WmNQemp3cm4zcVhjeDdDN3pMcFRBNzJGMzhGX3BIZm4tTUhhZXdrTEhkWmF4SS1GYUNDbXh5OVRocUpUQ3MzLVYwX0VKTHRSYXlyY2ZWR1Rhc3ViVFl0REFPMFNUOF8xb25tZw?oc=5 |
| news | July 2, 2026: Round of 32 Switzerland vs Algeria Prediction Market - Robinhood | https://news.google.com/rss/articles/CBMirAFBVV95cUxQNmlaUzczRmNndzJ6RWwzMTByTHZBRGpjT0haMVZieTBJNzNFVl9Ob0ZpZVdad1lCWU0yWjJNZU5TZ0h5ZkxPd1ZaanMxSnk5am9iQlF4NTF1MG1vRENyTG1HelNoV2lwcG9lMHU1SnNCczNTckpQeFNvNGtHWXVEQW9jYXV0cnJDcHBRQ2dhUUpLOEpCN2ktaGpDQ2FMdGhUS00zOHl4YU1Hdy0t?oc=5 |
| news | Switzerland vs. Algeria World Cup odds, picks and predictions - Houma Today | https://news.google.com/rss/articles/CBMiygFBVV95cUxPbm56bXZlRi1sYkVyeEtrY083cnd3OHFfbzlQOGd1dmJ1WTNsbGpXV2JMWDRPZkpsRlRzRTVoMThNODdMLVp4bHZtTm4tQnQ1T0tZVVd6T0F3VmVFMlNudG1ycTJFZV8zMUxWRmhwdXVHWFZNZm9VODhwS0lWS0hMdFVGdjJLUVR0QkF3ZF9Bd2piX0N3NENGTEVuSGRtckRORVV3ZHg1OEYyV0ZDQUNUbEVwMXNTSDlNck53NUt5TVdxODBPakcwYUxn?oc=5 |
| news | World Cup Group B odds for 2026: Latest Canada, Switzerland, Bosnia, Qatar standings - AL.com | https://news.google.com/rss/articles/CBMiX0FVX3lxTE5EclBiNVV3ZllJZ1JGSHBKdmFRcG5ZNEUycHNXNjJGbkJzRXVtSFp6UnhCZWdyWFNtQ1VHRUZGUWNWaVVkcmZBZ2k2MjFPYmdpR1VMWjB2cm9aLXE1ZFFv?oc=5 |
| news | Supercomputer Predicts 2026 World Cup Winner After Group Stage Concludes - Sports Illustrated | https://news.google.com/rss/articles/CBMinwFBVV95cUxQZ2xUYldoRElobzBZeWJCRjljV3lieWVuWjJOOGRzS3B6enAyYnhnX3VjS0t1ejJJdWp3ZVVPNHZUMTVPNnIzMFF1ellmWlNMYjFaZzJrcGtoT3M1LVZUQV9CcDM5b0VGbHJKMlFDVXFPODhWaHZQSVhmcU1nVC0zRTJ1a0VjTFhHU1puNWFYdGtQN3F0V1prUGFWcEZMNW8?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0080`
- Confidence: `0.3400`
- Edge: `0.0005`
- Reasoning: Switzerland appears to have reached the 2026 World Cup knockout stage and may be favored in its Round of 32 match against Algeria, which gives it a nonzero path. However, the evidence mostly concerns individual match betting rather than outright title strength. Major trophy-odds coverage still emphasizes stronger contenders such as France, and Switzerland is not presented as a top-tier favorite. The market price of 0.75% is broadly plausible, with only a tiny estimated edge, so no trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.008,
  "market_probability": 0.0075,
  "edge": 0.0005,
  "confidence": 0.34,
  "reasoning": "Switzerland appears to have reached the 2026 World Cup knockout stage and may be favored in its Round of 32 match against Algeria, which gives it a nonzero path. However, the evidence mostly concerns individual match betting rather than outright title strength. Major trophy-odds coverage still emphasizes stronger contenders such as France, and Switzerland is not presented as a top-tier favorite. The market price of 0.75% is broadly plausible, with only a tiny estimated edge, so no trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "World Cup 2026 R32 Switzerland vs. Algeria Prediction: Knockout Preview & Best Bets",
      "url": "https://news.google.com/rss/articles/CBMihgFBVV95cUxQcy1rRjdyejNyMkI5UFljV3RYemxncFhLRzBpeEpjS2djdDZlMFZPcFV4dTZvWFhyQzlHOTYtcUowMzdPWFBCd0NuVXFYTVE2WjhWd3dmVERGemM5OS1FVUY5bE03a1g4ZHZ3VTZOZmIzbU8tT2w2RHA1cjJmVFJlMGVYTHItQQ?oc=5",
      "summary": "Switzerland is listed in a Round of 32 knockout preview, confirming it remains alive in the tournament."
    },
    {
      "source": "news",
      "title": "Switzerland vs Algeria prediction: 5-1 Bet Builder tip, odds, team news | World Cup 2026",
      "url": "https://news.google.com/rss/articles/CBMi5AFBVV95cUxQSVVxM2lfUXJvZnQtV1oyQ2pDdUdSSmZSNzA3R05vZUZNOXJEY1o5emdmTm51RmFDQ09qYnNsZ1JVdkdQdDk0ZUh1T1BkQUFWNDRMei15WTBmY3lGcGQ3cWgydmF0a2NnOXN1RXFBZ2lkZ3hRb3NGMFVlVEhhX2hqT0lZam9kdk9GaWVZWVNGUDlBM0NPNGRtVUd0M3VRb1dxNlcwQW9zZGpMRkhBcGVoSUgxTm5rTTEtTnpiMm9uTTRUZlV2NmZkR3VTeG5iS0o5bXlqLUpCSXA5NGZUNmRWTTc3Skw?oc=5",
      "summary": "Betting coverage focused on Switzerland vs. Algeria suggests Switzerland has a realistic chance to progress from the first knockout round."
    },
    {
      "source": "news",
      "title": "Best FIFA World Cup Parlays for July 2: Spain, Portugal & Switzerland",
      "url": "https://news.goo...
```

## 19. Will Austria win the 2026 FIFA World Cup?

- Top market ID: `558975`
- Condition ID: `0xfe230d510eaf545198c0d62bb17871e5fe8989f1b19aa54c0c062b858360987c`
- YES/NO price: `0.0015` / `0.9985`
- Duration: `92823 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/cd3d7221-3686-4832-87b8-00b34f513ae7.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558975`
- Selected condition: `0xfe230d510eaf545198c0d62bb17871e5fe8989f1b19aa54c0c062b858360987c`
- Selected question: Will Austria win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Austria, 2026 FIFA World Cup, FIFA World Cup winner, Austria national football team, 2026 World Cup odds`
- Queries:
  - Austria win 2026 FIFA World Cup odds
  - 2026 FIFA World Cup winner Austria prediction market
  - Austria national football team 2026 World Cup chances
  - 2026 World Cup outright winner odds Austria

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Austria win 2026 FIFA World Cup odds | 10 | 16 | news:ok(15), reddit:ok(1) |
| 2026 FIFA World Cup winner Austria prediction market | 10 | 15 | news:ok(15), reddit:ok(0) |
| Austria national football team 2026 World Cup chances | 10 | 19 | news:ok(15), reddit:ok(5) |
| 2026 World Cup outright winner odds Austria | 10 | 15 | news:ok(15), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Spain vs. Austria odds, prediction, time: 2026 World Cup Round of 32 picks from expert on 12-5 roll - CBS Sports | https://news.google.com/rss/articles/CBMiqgFBVV95cUxNQXlsYklUNXYxNmRpM0lmcGRWdlNjYms4VFJfTXl5T2U5MHk4VnF3UVhadlQ4dzBBSFhTOFNlYVlFd09sUlZ2cWpkYkctdFBQdi12ZUg1a3RZVFVNcFBWcVdDdGExOVpRM1A2Ml8wR3JLYUs0eHMtdC1vQ0FkSVBOZlNJQ0V0bmFoUzlLN01PbkRhWkFmbU4yODBHSXdOcFdUR2tYcjNDdmI3UQ?oc=5 |
| news | Spain vs Austria Picks, Tips, Odds & Best Bets: 2026 World Cup Round of 32 - RotoWire | https://news.google.com/rss/articles/CBMitwFBVV95cUxNZ0twZjIxSFdzaGl5Zi1nMEg2andiZEVHLTQ0WXh2R2FINW5XNlJBV1V2V2UxLXhmUTI3U3dfX0E4NWlVOTVualhJUU8xdzBEZTVvdjlUR3R0elI0NDhJVUFsUjV6ZGdYMnc2Mm9OamctcS1sam5JZEpjQ243UE5HZk9iVUxLNWZpQ2tsSVNvWmhKN3lsS0J3YVhhS1ZUV2w0VDdadU5XcVg5T1dzX0hYN1ZBVVd6aFk?oc=5 |
| news | Spain vs. Austria Prediction: 2026 FIFA World Cup Preview and Best Bets - VSiN | https://news.google.com/rss/articles/CBMimgFBVV95cUxPTVd4SlVYVlZGZFduX25haTA0Qjg5ZnhWV1YtVnJVZF85LU1vNWMyN3BoV2lmd3lkTExMakhrZGdzWU5fTnVKMVA2ZTJGaFFEcFM0Nk1mNnJRWTJSVnRZd2U0NDJ5OG43WTI4ZDJwbTdmSlEwWHVMQXd0X2FRWHFobTNuOXJKVnB2b2F6OWJtbEl0QUpuWlA3Uk9R?oc=5 |
| news | Spain vs. Austria World Cup odds, picks and predictions - El Paso Times | https://news.google.com/rss/articles/CBMiwwFBVV95cUxNcy1OUHlxUmdTM0NRZTlwWktaa3ZtMlZuV1hMWnV4ZC1VZEZ2cklrUERWQm00ZE9nOWFya2stZjhVU2c0bUdORTRWM19XdWhsaGhTU3hPMFk5QmZiTTdkS0NfRGFiX09kTFYyWEJoVURsVVRCOFh2UGs1cFRVYVlTb2JlY3JvMUFyekhJUHhtajU4SC1kWlF2Yk4yRUpvQ0hpRU4xUE82WDQ3MUQtTjBocURsdkMtd0hTYmxKazhyd3dlZE0?oc=5 |
| news | Spain vs Austria Predictions, Odds & Best Bets: Thursday, July 2 World Cup Match - Covers.com | https://news.google.com/rss/articles/CBMikwFBVV95cUxPeUJVT01zVjAtRXJyRHVMeS01UUgwODBqR3pNQ0ZRMldoRlN5cjVZSTA2U2ZLNzZfaUtRamFWX3JQTmlXMlBERERTSW4weVRqQUlFUXZ6cjhaVnhpU2Q1d1k4RFhIcnd5SDRZU2c3NkRLYXlJRFlKWi1QX1R2YUR1X29LUktDSnAwemhLck02WEw4UGc?oc=5 |

### LLM Decision
- Action: `BuyYes`
- Probability YES: `0.0040`
- Confidence: `0.4500`
- Edge: `0.0025`
- Reasoning: Austria appears to have reached the knockout stage, which makes a 0.15% title price look low for any still-alive team. However, Austria is not presented as a top contender and may face Spain in the next round, so the true probability remains very small. Estimated fair probability is around 0.4%, giving a positive but uncertain edge.

LLM raw output excerpt:

```json
{
  "action": "buy_yes",
  "probability": 0.004,
  "market_probability": 0.0015,
  "edge": 0.0025,
  "confidence": 0.45,
  "reasoning": "Austria appears to have reached the knockout stage, which makes a 0.15% title price look low for any still-alive team. However, Austria is not presented as a top contender and may face Spain in the next round, so the true probability remains very small. Estimated fair probability is around 0.4%, giving a positive but uncertain edge.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "2026 World Cup Group J: Wild Austria-Algeria tie locks Iran out of knockout rounds",
      "url": "https://news.google.com/rss/articles/CBMi5AFBVV95cUxPMHFXYzU0anBFem1tQzlCNE9sZU9kV2dNLWFzRzhLVjhFOFBWSWZkMFktdkNZZWpNV0pMN1lWaUpXeG5NMXI0Vm9mSjBVWEItV0RnMV90Y0xHYW42alp3UzVXckZiYTAtQS1TOHBjUUllMUtmQ0RnRHZ0VjN0bU95b01SUlNPRXF5ZHBFLTQtWnR2dUFVWHB3dUdnb1FwTlJqZXdpeUt1VTRHaEJYbFJhYVBuUkNGVHh6S25vU0dfbVU3bmxuc0c0NFROTk5fcVYtWmp2Q3lELWN4MndGaDJQYXYzM3c?oc=5",
      "summary": "The title indicates Austria's group-stage result affected knockout qualification, implying Austria remained relevant and likely advanced."
    },
    {
      "source": "news",
      "title": "2026 World Cup: Iran falls 1 spot short of knockout round after wild Algeria-Austria finish",
      "url": "https://news.google.com/rss/articles/CBMi3gFBVV95cUxNeWpJY1VmOUVxTDFXdFl2M2I1d1AzOTRBa2NUREs4V1Q2endYY3l4Mi1kR05PVnNBU01oLUtGUkpmb1dTMl9Nd0FXdXdLVHlUWlhCMVNjOWlRV1UwME5qM2VUTkJLZWJpZkYxU1VJWHdiNS1yWFI4MXFZQ2tlR2FXUDBTVnVKMXJVcDhNRlU1M0F5eDdVeFd5cENqOWpzMGl1Rmt6QkdXdVhFT202Qzd3b2NfUFpfYXRRcHI1WXRKQlRHUnZqd2dVY0ttcDJjT01PSGd1a25XU0VjTDhNTXc?oc=5",
      "summary": "Austria's match result was decisive for the final knockout spots, supporting the view that Austria is still in the tournament."
    },
    {
      "source": "news",
      "title": "Austria World Cup 2026 odds: Latest odds on Austria to win the World Cup",
      "url": "https://news.google.com/rss/articles/CBMihAF...
```

## 20. Will Spain win the 2026 FIFA World Cup?

- Top market ID: `558934`
- Condition ID: `0x7976b8dbacf9077eb1453a62bcefd6ab2df199acd28aad276ff0d920d6992892`
- YES/NO price: `0.0995` / `0.9005`
- Duration: `76416 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/ff98520b-e2e2-4579-8686-1e0b82f0f554.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558934`
- Selected condition: `0x7976b8dbacf9077eb1453a62bcefd6ab2df199acd28aad276ff0d920d6992892`
- Selected question: Will Spain win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Spain, 2026 FIFA World Cup, FIFA World Cup winner, Spain 2026 World Cup odds, World Cup 2026`
- Queries:
  - Spain win 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup winner odds Spain
  - Spain 2026 World Cup betting odds
  - FIFA World Cup 2026 outright winner Spain
  - prediction market Spain wins 2026 World Cup

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Spain win 2026 FIFA World Cup prediction market | 10 | 22 | news:ok(25), reddit:ok(1) |
| 2026 FIFA World Cup winner odds Spain | 10 | 18 | news:ok(15), reddit:ok(3) |
| Spain 2026 World Cup betting odds | 10 | 17 | news:ok(15), reddit:ok(2) |
| FIFA World Cup 2026 outright winner Spain | 10 | 15 | news:ok(15), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | World Cup Final 2026: Winner Prediction, Odds & Picks - Squawka | https://news.google.com/rss/articles/CBMigAFBVV95cUxPckhjWjFOZS1TVS1BOUMtcnBOSlp0S0tZUUUxV29kTS1uTHh1M3JqVU1YRkc0VGUtUTdiS2xDYl9teFpRNm5rTXNKNFVSTjQycktNSER3c3JoSzJ1OVpqcnZNOUVCbnBQa252a3BsY2ZoOGdiLUF0WEtid3laWGZsWQ?oc=5 |
| news | July 2, 2026: Spain vs Austria: Method of Victory Soccer Prediction Market - Robinhood | https://news.google.com/rss/articles/CBMirAFBVV95cUxQaUhCbTF5UFBLOFptTWVrRk1fajg0QzhERU82VVdaLVFVY2l4MlRHcEZuSnBwSmplVk1QZGtDZXN3MFJSZnoyb3ozNm93cjRMV3RyNmxWaXJSMmlmNFlPOHFmT1FoWkY2VmZPck9aY3VKdHVYcU90Y0hfWGNGVEo0WFhQSTlKWHM5WHY0UkRSMkw2ZjRaQ3diTzkxd0V2OEt2M25STjRBX0tuNDVC?oc=5 |
| news | Spain vs Austria Predictions, Odds & Best Bets: Thursday, July 2 World Cup Match - Covers.com | https://news.google.com/rss/articles/CBMikwFBVV95cUxPeUJVT01zVjAtRXJyRHVMeS01UUgwODBqR3pNQ0ZRMldoRlN5cjVZSTA2U2ZLNzZfaUtRamFWX3JQTmlXMlBERERTSW4weVRqQUlFUXZ6cjhaVnhpU2Q1d1k4RFhIcnd5SDRZU2c3NkRLYXlJRFlKWi1QX1R2YUR1X29LUktDSnAwemhLck02WEw4UGc?oc=5 |
| news | Prediction Markets Pick Their FIFA World Cup Winner as Knockout Rounds Start - BeInCrypto | https://news.google.com/rss/articles/CBMigAFBVV95cUxOZ0tGUjJPeEJadlZzV1NWWmxlSWZGblh5RWNpS1pRV2hfNHlFc3lhNTFibGZHelZPQlVLWS1nRkp4Uy0zSWd5TUhVNWRQSFdRMHhjRjNzeEw5bUYxUzFpZTc4UXBnZ0N5MnZNZUIxdmZFS2dPUmJpVG8zWEdweW5rWQ?oc=5 |
| news | World Cup 2026 odds: Ranking every team still alive to win title - USA Today | https://news.google.com/rss/articles/CBMiuAFBVV95cUxQZWx1bGJZanR3LXIzcW12aWdRcUlEeXc4R2tyNlhIb0dCY0N1Sm1uWWYtd0FrLUZGcW00OG1PLTZ0eWNEazNPWXJTZWZ2Y2JENnczNGxGSVBtcy1naHJjRGkwVHNmQWZUaVpPWkdtSG1WV29xUlNqa1JhUU9sVFl4Vks1X2JMZVZUMnZEWWxKRzlXQUdVVXJiV185THBUc25GTXBybE1nRG5VOUR0R2dKY3NZWGVBVzhh?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.1100`
- Confidence: `0.4200`
- Edge: `0.0105`
- Reasoning: Spain appears to be one of the leading contenders and is still being actively priced in outright World Cup odds, but the evidence is mostly secondary betting-odds coverage rather than hard team news or model projections. The market price of 9.95% is broadly plausible for a top-tier contender in a large knockout tournament. I estimate Spain slightly above market, around 11%, but the edge is small and the evidence quality is not strong enough to justify a trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.11,
  "market_probability": 0.0995,
  "edge": 0.0105,
  "confidence": 0.42,
  "reasoning": "Spain appears to be one of the leading contenders and is still being actively priced in outright World Cup odds, but the evidence is mostly secondary betting-odds coverage rather than hard team news or model projections. The market price of 9.95% is broadly plausible for a top-tier contender in a large knockout tournament. I estimate Spain slightly above market, around 11%, but the edge is small and the evidence quality is not strong enough to justify a trade.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Spain to win World Cup 2026 odds: Find latest odds to win outright, top goalscorer and Group H",
      "url": "https://news.google.com/rss/articles/CBMikgFBVV95cUxPUl9QZzRzTlhxMnFPRnlNTm0wQ09VUUlWR0RWYmUzcUZPcWJIQl83YkVwSHpYRDN5MlNibXlNMUQ1ZnJGZ2VUc1Y3X1FhZUNkREFaT0gxUnpHck54eGNLVm1xWVlaVXB1QTVGdktvWGdXT2JJTTdfc1JlTlo2dmdHRm1VQlR5blVWcExZSWh1b2xIZw?oc=5",
      "summary": "Dedicated Spain outright-odds coverage indicates Spain remains a relevant contender to win the tournament."
    },
    {
      "source": "news",
      "title": "2026 FIFA World Cup odds: Complete odds for soccer's biggest tournament",
      "url": "https://news.google.com/rss/articles/CBMiZEFVX3lxTE5Jd1IzTzQtVkpsZnBIazUza0NfYjVXaGhSZjFRajFfaUVOTkNucmN4M0lMNEMxRU4xWVQ2aXVJSmhWTTB1VmtnRHVBYzF1QjkzZ1FPWEFVU0tlVnRrLUw3REt4NTA?oc=5",
      "summary": "Broad odds coverage likely places Spain among the main contenders, supporting a non-trivial title probability."
    },
    {
      "source": "news",
      "title": "Who will win the World Cup 2026? Latest odds, favorites, predictions and FIFA rankings",
      "url": "https://news.google.com/rss/articles/CBMi1gFBVV95cUxOamxCSmpFd292MWJsSGktejlmZG1aYm1ranM4T2NnRzdVUVBFQWItcVNWd1E4SkVreDRnelBtN0o0bGMwTkFGV3RuUzdPcmd1SjNiMmpoT1Q1a1k4UWFfeUpMcGtkSXBQU1JfRUl1VW9JNVdxcW8yTExaSE1pQUFrQTVuc0NQWUt5RWx...
```

## 21. Will Brazil win the 2026 FIFA World Cup?

- Top market ID: `558937`
- Condition ID: `0x30d55d8124ee1e12dabe89201badc45669b81dff69e4ce44d961f32878ec178a`
- YES/NO price: `0.0645` / `0.9355`
- Duration: `59229 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/7744ff55-d006-4a80-90bc-813bc5628483.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558937`
- Selected condition: `0x30d55d8124ee1e12dabe89201badc45669b81dff69e4ce44d961f32878ec178a`
- Selected question: Will Brazil win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `Brazil, 2026 FIFA World Cup, FIFA World Cup winner, Brazil 2026 World Cup, World Cup 2026 champion`
- Queries:
  - Brazil win 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup winner Brazil odds
  - Brazil 2026 World Cup champion market
  - Will Brazil win the 2026 FIFA World Cup
  - 2026 FIFA World Cup outright winner Brazil

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Brazil win 2026 FIFA World Cup prediction market | 10 | 18 | news:ok(15), reddit:ok(5) |
| 2026 FIFA World Cup winner Brazil odds | 10 | 21 | news:ok(15), reddit:ok(8) |
| Brazil 2026 World Cup champion market | 10 | 28 | news:ok(25), reddit:ok(15) |
| Will Brazil win the 2026 FIFA World Cup | 10 | 44 | news:ok(25), reddit:ok(20) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | World Cup Final 2026: Winner Prediction, Odds & Picks - Squawka | https://news.google.com/rss/articles/CBMigAFBVV95cUxPckhjWjFOZS1TVS1BOUMtcnBOSlp0S0tZUUUxV29kTS1uTHh1M3JqVU1YRkc0VGUtUTdiS2xDYl9teFpRNm5rTXNKNFVSTjQycktNSER3c3JoSzJ1OVpqcnZNOUVCbnBQa252a3BsY2ZoOGdiLUF0WEtid3laWGZsWQ?oc=5 |
| news | Brazil vs Norway World Cup round of 16 prediction, odds, preview - USA Today | https://news.google.com/rss/articles/CBMixAFBVV95cUxPdTRVTUFtd0N0LUd6RUtqSmFPaXU1ZjBHLWxZY1Z2T2F4bDZBazVic1dEaVZjdklvVWUyZWRaR3NSS1ZtcWg4WUctaGtEbWZTcDNQME9aNThTRTdhN2JNeTd3cU5LbVp4V1dOUElfUkNlc1dfQ2FsSk12bm9YZ3l1NUM3OUlSZmZBdEt1NmJ0MmV3dXBJVnRlWGR2LVRnVVRlVlhHblMxSF9idUcwX0o3U1BERzFCYW1PU01ZV09fdjFjbFFF?oc=5 |
| news | 2026 World Cup Brazil predictions and preview: Team trading guide for 2026 soccer - AL.com | https://news.google.com/rss/articles/CBMiZEFVX3lxTE9xX1h6RXk0YmZ0NHVCSUMwQWt6aWhLNVVFOXNfWlhsdzFRVmRNWTNCclkzcHlhdE1BeEh3TXc3NmYxV3ZkcExqNnVFNG9SVWxWdHd4aU53RE8wYXg1bHpKWVNsa1E?oc=5 |
| news | Brazil advances to World Cup last 16 after comeback win over Japan - Crypto Briefing | https://news.google.com/rss/articles/CBMimgFBVV95cUxNMFhhOC0xVW5mRUd6VmlKWXVTa3YySktVYVdTVjFOVzN4ZEhMX2FFQnhpN1JjUmlNdDNpZ3JaYnRGVm9CakNPRVJIWGltX1dCazcxMUJEZ19UYWNZcU9NdlIxTEMwS21XQ19RR1pkd21WTmxaUkYtOTJ4WHRLd0gxQmJ5LVhzYy1DYURDRmVUdG1KdFU4OWZldkNR?oc=5 |
| news | Japan vs. Brazil World Cup prediction: Odds, picks, best bet for Monday’s Round of 32 clash - New York Post | https://news.google.com/rss/articles/CBMiwwFBVV95cUxOYnFCbzBSUElReGNEc3ZYclJiWVc5YUx1aDhsMlUyRlVBTkJYTi0tczlzb0ZtLTkzb09XUVlZYkQ1QUxYbnRsNUJVNFJDNE9ub2tIVVViOGdqTkJDcVIyM2NaN3pBU3FmRlVBa1M3TlphNTBXaG5iNW5NNDdFSFNfc3hVWWFpQ2JFUDBfM0NFTjN4dVJYc3BvZkl1WDZpMF9DMFhkNUFJVlRMcmloX2lHdmdsYWVWbW5oUnU5NHZSblNyU2M?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0800`
- Confidence: `0.3200`
- Edge: `0.0155`
- Reasoning: Brazil appears to be a top contender and at least one cited item suggests they remain alive after beating Japan in the Round of 32, which would make a 6.45% market price somewhat low if accurate. However, the evidence set is mostly odds/preview articles rather than confirmed tournament-strength information, and several stronger contenders such as France are cited as favorites. Because the edge is small and the most directly positive evidence is from a less-established source, no trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.08,
  "market_probability": 0.0645,
  "edge": 0.0155,
  "confidence": 0.32,
  "reasoning": "Brazil appears to be a top contender and at least one cited item suggests they remain alive after beating Japan in the Round of 32, which would make a 6.45% market price somewhat low if accurate. However, the evidence set is mostly odds/preview articles rather than confirmed tournament-strength information, and several stronger contenders such as France are cited as favorites. Because the edge is small and the most directly positive evidence is from a less-established source, no trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Japan exits 2026 World Cup after defeat by Brazil in Round of 32 - Crypto Briefing",
      "url": "https://news.google.com/rss/articles/CBMilwFBVV95cUxOSDQ0U1ZUYnNQaU9CMG8wQVlYenJ6RGVNT2YzTTZsYjNWNmRad2dQeEFha0pGb1ZqQ1dVZnFkbjNBUUItb0tqaG5DTk5obmVCRGhtUkhNWEtxY2ZBTHhsRGxWZHBwSHZ3SS02V0VvQmdIREJoMkxOQjFHNm5RZGg2Y0dGVWY1RUIyOHIxeDN1OU9IZUVYd2dr?oc=5",
      "summary": "Headline indicates Brazil advanced past Japan in the Round of 32, keeping their title chances alive."
    },
    {
      "source": "news",
      "title": "2026 World Cup Brazil predictions and preview: Team trading guide for 2026 soccer - AL.com",
      "url": "https://news.google.com/rss/articles/CBMiZEFVX3lxTE9xX1h6RXk0YmZ0NHVCSUMwQWt6aWhLNVVFOXNfWlhsdzFRVmRNWTNCclkzcHlhdE1BeEh3TXc3NmYxV3ZkcExqNnVFNG9SVWxWdHd4aU53RE8wYXg1bHpKWVNsa1E?oc=5",
      "summary": "Brazil is significant enough among contenders to receive a dedicated trading and prediction preview."
    },
    {
      "source": "news",
      "title": "World Cup 2026 winner odds: Latest outright odds after Germany's round of 32 exit - Squawka",
      "url": "https://news.google.com/rss/articles/CBMihgFBVV95cUxPb0oxbGg2ZkN2NDQ1VGtpbi15a3pyTWN2emFlQTltaUhyQU1BSk9iWDZUVmczZXNYV3EtaXNyT3FkcU9BMktDNDI0ZVlGelVnc3NBNGlGNjRTNW1vQ2d0VGliWGc3cFNKa3VIMj...
```

## 22. Will England win the 2026 FIFA World Cup?

- Top market ID: `558935`
- Condition ID: `0x375409bc5eeeff961e82b479caeccc20f33d15738e5bce1186d628aa3d9dfb1f`
- YES/NO price: `0.0825` / `0.9175`
- Duration: `69043 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/2815ff57-2234-48e4-a71c-edb11f3ecccd.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `558935`
- Selected condition: `0x375409bc5eeeff961e82b479caeccc20f33d15738e5bce1186d628aa3d9dfb1f`
- Selected question: Will England win the 2026 FIFA World Cup?
- Matches top market: `true`

### Search Plan
- Keywords: `England, 2026 FIFA World Cup, World Cup winner, England national football team, 2026`
- Queries:
  - England win 2026 FIFA World Cup prediction market
  - 2026 FIFA World Cup winner England odds
  - Will England win the 2026 World Cup market
  - England 2026 World Cup outright winner betting odds
  - FIFA World Cup 2026 winner prediction England

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| England win 2026 FIFA World Cup prediction market | 10 | 27 | news:ok(25), reddit:ok(2) |
| 2026 FIFA World Cup winner England odds | 10 | 19 | news:ok(15), reddit:ok(4) |
| Will England win the 2026 World Cup market | 10 | 38 | news:ok(19), reddit:ok(20) |
| England 2026 World Cup outright winner betting odds | 10 | 15 | news:ok(15), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | World Cup Final 2026: Winner Prediction, Odds & Picks - Squawka | https://news.google.com/rss/articles/CBMigAFBVV95cUxPckhjWjFOZS1TVS1BOUMtcnBOSlp0S0tZUUUxV29kTS1uTHh1M3JqVU1YRkc0VGUtUTdiS2xDYl9teFpRNm5rTXNKNFVSTjQycktNSER3c3JoSzJ1OVpqcnZNOUVCbnBQa252a3BsY2ZoOGdiLUF0WEtid3laWGZsWQ?oc=5 |
| news | México favored against England in World Cup knockout clash as crypto prediction markets surge - Crypto Briefing | https://news.google.com/rss/articles/CBMihAFBVV95cUxOcWM5T3BhWE5nd290Z1pPQTAxQjFlZzhDWWoxTnh1Ujd2MFJhbEdvaTVyQ0c5b0dDVGg2OGgwUjFBS3NFbmZHZzBFX2FndTJ6b3lBZ3doYzh0VENTUEhfeTRGVURYOTFjaDVZNjBZaFQzR19lWDdKdFZ2ejEyTG1ZdHdfckg?oc=5 |
| news | England vs. DR Congo prediction, lineups, odds and bet builder tips for World Cup Round of 32 match - sportingnews.com | https://news.google.com/rss/articles/CBMi2AFBVV95cUxPZWJqZkVjdEVrQjNFZW15VGpUM29lTXJpZzVmY05ZWVYxNkFiWjd4YjJveDVRSW9kVkMtVHRHTjIxcTNRRUg3alNNRk45SWdGZnA2WGtjejc2ZTJVdm53MThTM19zMWgwRUlzQzN6M0I3N0RRUnR3R0dlck1OR2hpdW0wbkRaMElBMjJQYzI4R2hFNGZuZEVQV3UxY3ZCNmxFN2Jwdml5WEdCVlVNUXlxeDdRUUZUZEo1TVNjOEs1d3o3VzBDZTVCelJ1U2JuVG1reDFxaW0zdWc?oc=5 |
| news | England vs Congo World Cup prediction, picks, analysis - USA Today | https://news.google.com/rss/articles/CBMixAFBVV95cUxQME1jWmJEaUxHbGQ3eVpJWWtjLU1hUE55NUQ4SVd5SWg1US1LSzluWk1ZSXV5ZWRkaDBQOFNCTXRBc3hpam9jdHFnenhBRkZibWo2UWI1cGZGUWdoaFQ2dHo0RFBlRVgzRGlqNmhqTFZJRDd4WmVpQ2Q5aFNKQmJxSjJKY21pNkpMbzVOTmwxNkFXbzJ0SHBIeDJROTN1THJUa1l0bUxOeThiM0FkcWZPeXhyWUlNTlAwNE5tckRVVkF1aUZ0?oc=5 |
| news | 2026 World Cup England predictions and preview: Team trading guide for 2026 soccer - AL.com | https://news.google.com/rss/articles/CBMiZkFVX3lxTE1CUUFYRVF2alVnYkUxbEI0ZENhMlJpbEsxcXgzRnRLVjRDNzVWV25Wa2RZcVVaRlR4STYzSDFGQzluRHU5RFZ3SGt6RUJkUUxTcTBPcUhZMW5mb0dBRFZrT09YNUppQQ?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0850`
- Confidence: `0.4400`
- Edge: `0.0025`
- Reasoning: England appear to still be alive in the 2026 World Cup knockout stage and are being treated as a serious contender, but the evidence is mixed and mostly consists of odds/previews rather than decisive new information. A current price around 8.25% looks broadly reasonable for a strong team in the last-16/knockout phase that still likely needs four wins against increasingly difficult opposition. The estimated edge is very small, so no trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.085,
  "market_probability": 0.0825,
  "edge": 0.0025,
  "confidence": 0.44,
  "reasoning": "England appear to still be alive in the 2026 World Cup knockout stage and are being treated as a serious contender, but the evidence is mixed and mostly consists of odds/previews rather than decisive new information. A current price around 8.25% looks broadly reasonable for a strong team in the last-16/knockout phase that still likely needs four wins against increasingly difficult opposition. The estimated edge is very small, so no trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "World Cup schedule, results: USA advances despite losing Folarin Balogun to red card, England and Belgium also advance",
      "url": "https://news.google.com/rss/articles/CBMi3wFBVV95cUxOU0RVckFGazBlUUNaYjJGNTM1RFltb29MdHl5SGRLbTB3SF9TY0VSVGpCeHpQRm1OZWlYazhqN2pIenVqN1hjNjVCbHhoRlVtTzM3R3R5XzB3Q3NPVlY3eWNHSEdlLVFXSElVdHFqRzlPcS1qRE5aUm5jNUNONUtMb0tobXlJY2lPU2ZoYnptWEtSbjI4Mmc0eGF6dG9oZHdsR1ZtNHJkajRISGYtSHFQcTVXYVFKeVdicWVpRFlVbnZuVTloazBiSWlfTWZhVGlRSjljM3JDNjhLakFuZk5z?oc=5",
      "summary": "England are reported to have advanced, confirming they remain in contention."
    },
    {
      "source": "news",
      "title": "2026 World Cup Odds: Mexico Opens As Underdog vs. England In Round of 16",
      "url": "https://news.google.com/rss/articles/CBMib0FVX3lxTE1lY3lQaGxnZVE0RncxWnRydk9Fd2N3MFRVQ05VRzlYRnJleVpBX2hsSmVHSElmcE4xYm8ta2QtVmN2d1NZNlAxa2RkUkV1dWJjY0JmaEVPUG9VOVRaX0N6TXV2V0VpNENHazRoM3BDRdIBb0FVX3lxTE5TaUVFem4yT2dYLS1xVWk0R2d1a0hoeGEyeXNRSUFRQWlrc2xVZmplUkNxSVpjemQ1bDM0UHJteDcydkdvcXhIb1ItQXZDaUhCdmVvbENlcF9DbXRGT1dvT3NHRmdZNlp0MUlqM2VsRQ?oc=5",
      "summary": "England are described as favored over Mexico in a knockout match, improving their path relative to being an underdog."
    },
    {
      "source": "news",
      "title": "England World Cup 2026 odds: Latest outright odds after DR Congo com...
```

## 23. Will Jesus Christ return before 2027?

- Top market ID: `703258`
- Condition ID: `0x0b4cc3b739e1dfe5d73274740e7308b6fb389c5af040c3a174923d928d134bee`
- YES/NO price: `0.0185` / `0.9815`
- Duration: `63482 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/4fc5156a-affb-4c0b-b044-e0b4d0c7d155.json`

### Market Selection
- Selected ID: `703258`
- Selected condition: `0x0b4cc3b739e1dfe5d73274740e7308b6fb389c5af040c3a174923d928d134bee`
- Selected question: Will Jesus Christ return before 2027?
- Matches top market: `true`

### Search Plan
- Keywords: `Jesus Christ, Second Coming, return of Christ, before 2027, Christian eschatology, end times`
- Queries:
  - Jesus Christ return before 2027 prediction market
  - Second Coming before 2027 odds
  - Will Jesus return by 2027 forecast
  - Christian eschatology 2027 prediction market
  - return of Christ by 2027 betting odds

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Jesus Christ return before 2027 prediction market | 10 | 15 | news:ok(15), reddit:ok(0) |
| Second Coming before 2027 odds | 10 | 33 | news:ok(15), reddit:ok(20) |
| Will Jesus return by 2027 forecast | 10 | 18 | news:ok(15), reddit:ok(3) |
| Christian eschatology 2027 prediction market | 0 | 0 | news:ok(0), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Will Jesus return this year? Prediction market resets wager for 2026 - NewsNation | https://news.google.com/rss/articles/CBMihAFBVV95cUxOWmtkcThNRG1SYXk2UUktR2FyM1ZJVDAwVWlLa05OSnBaVVAtM09rUWkwQmUteWlZczk2Y1IwaXhZNkQ0ZDVnQ0NQMjRIQnJaUHduNFdncUJiRUR5U09pdjVrdHVWX1JPTEkyS2F0UlZJZ0tSYldlajI2TWNqYzBjaDNWdV_SAYoBQVVfeXFMTUI5WUZjeVJISC1LUXdoWnlRU2pwbVZaanZKZHloUVU1MmpTTFNfRkhqZWh5Y2FZdVB1Ql9jWGs4RUFqbk1iazI1M09yNDI4LWFIMzZvVFE0Wkc2clB3ZnJFbWpWeVVnYUZyZ3NGNENnV0pSV3RBd3JDSDAxWFRxWHprSV9peFItRVVB?oc=5 |
| news | Bets Against Jesus Christ’s Return in 2025 Pay Out Big On Prediction Markets - 2oceansvibe News | https://news.google.com/rss/articles/CBMirwFBVV95cUxNelpHa0E4am44c2Zhalo1dVNMZi1DdUdYWGpmUzdKbmYya2d1VWNOUmF0TFhPbHZyWk1JRWJEVTJwbkhndlBWRmFTM1ZYeGpaZkFaTVlORmRjNmQ3a3U4U2h5Rl93ZVhZSUg2MU40ZzFJOF9TQkFEaDZqNDhoUGR6Z254OVNSNkN5Znc5b0dLV1dIWnlXbll1SXd6U2llSXhKMEZEdk5tdGhIaUxNTXpV?oc=5 |
| news | Why Polymarket's 'Jesus To Return In 2026' Market Hit $29M In Volume - Sahm | https://news.google.com/rss/articles/CBMitwFBVV95cUxPRjFFdDAzbHlMbXhzS216b0dwZUpGTWF1M3FUa0Q4NGZrM3pKUzNiSmZRMkRvblRUN21wc1BSb3lDSk5nZUhoZkVnV3lPdFV4anVoODdqdC1Nb3JZUUZITTFzRzJwMFVBTGNZVVFxNDJIMHVWNkJfSHJpNVk4ZXY5WXlMTWl0SURuLUh2anZydktrSEtTV3VFVVhPdmJrdnhnNXFOX2VkLTAybE9BbWRaTFFiWnBsazg?oc=5 |
| news | Jesus Christ did not return in 2025. While it's obvious to most people, there's never been more goo.. - 매일경제 | https://news.google.com/rss/articles/CBMiT0FVX3lxTE1BVTRxaERZdHFJbDVSc2c5VmZnaV95Vm9IMEhMb181MFUxOGRQdTFGZ2c0c0N0SkxqUjV1R2xEZFJFaWd5bWZINnJjaEo2Wmc?oc=5 |
| news | Checking in on Polymarket: Bets on Christ's Return Jump on Bets That Bets on Christ's Return Will Jump - Gizmodo | https://news.google.com/rss/articles/CBMiygFBVV95cUxOUFJSOTdfb0huRjFRaHpyTzJXcDF5MkR0TW5mamZyVjRIc2xVQWZjUDNFbFJwMmM1NmlsZUpuNXJZUG9BeUQyTkFJT1lLV09nNnJON1FGVzhIYnhrVGQ3UHdFTUNfeDhKNm9fSm1WZHNtYklLdkE4dXBCc0ZHQ3JhRXhRdnU1T3JZOFhoMm1YN1RicnFzMzVrTS1fNzcyRWduX2loODd6cDNTWmFvbG15UEVBak1RaVVHZ21lejNkcWJSRUlHZG9QMjhn?oc=5 |

### LLM Decision
- Action: `BuyNo`
- Probability YES: `0.0000`
- Confidence: `0.7600`
- Edge: `0.0185`
- Reasoning: There is no credible empirical evidence that Jesus Christ will return before 2027. The relevant news items mostly describe betting-market activity, viral attention, or glitches rather than substantive evidence for the event. Historically, specific Second Coming predictions have repeatedly failed, including the referenced 2025 market. The YES price of 1.85% appears far above any evidence-based secular probability, though confidence is limited by market-resolution ambiguity and the inherently theological nature of the question.

LLM raw output excerpt:

```json
{
  "action": "buy_no",
  "probability": 0.00001,
  "market_probability": 0.0185,
  "edge": -0.01849,
  "confidence": 0.76,
  "reasoning": "There is no credible empirical evidence that Jesus Christ will return before 2027. The relevant news items mostly describe betting-market activity, viral attention, or glitches rather than substantive evidence for the event. Historically, specific Second Coming predictions have repeatedly failed, including the referenced 2025 market. The YES price of 1.85% appears far above any evidence-based secular probability, though confidence is limited by market-resolution ambiguity and the inherently theological nature of the question.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Jesus Christ did not return in 2025. While it's obvious to most people, there's never been more goo..",
      "url": "https://news.google.com/rss/articles/CBMiT0FVX3lxTE1BVTRxaERZdHFJbDVSc2c5VmZnaV95Vm9IMEhMb181MFUxOGRQdTFGZ2c0c0N0SkxqUjV1R2xEZFJFaWd5bWZINnJjaEo2Wmc?oc=5",
      "summary": "Reports that a prior Jesus-return market for 2025 resolved negatively, consistent with failed date-specific Second Coming predictions."
    },
    {
      "source": "news",
      "title": "Bets Against Jesus Christ’s Return in 2025 Pay Out Big On Prediction Markets",
      "url": "https://news.google.com/rss/articles/CBMirwFBVV95cUxNelpHa0E4am44c2Zhalo1dVNMZi1DdUdYWGpmUzdKbmYya2d1VWNOUmF0TFhPbHZyWk1JRWJEVTJwbkhndlBWRmFTM1ZYeGpaZkFaTVlORmRjNmQ3a3U4U2h5Rl93ZVhZSUg2MU40ZzFJOF9TQkFEaDZqNDhoUGR6Z254OVNSNkN5Znc5b0dLV1dIWnlXbll1SXd6U2llSXhKMEZEdk5tdGhIaUxNTXpV?oc=5",
      "summary": "Notes that traders betting against a 2025 return were paid out, reinforcing that recent analogous prediction markets have failed."
    },
    {
      "source": "news",
      "title": "Bet Against Christ’s Return Pays 5.5% Annual Gain on Polymarket",
      "url": "https://news.google.com/rss/articles/CBMiswFBVV95cUxNejllemxoLXBGN3lDSjlMZ3dyV1VoNy16d3ZMbkdYdEV2Sm1XdDY0ejM2a09...
```

## 24. Will Oprah Winfrey win the 2028 Democratic presidential nomination?

- Top market ID: `559687`
- Condition ID: `0xe06a7e94cf2fa8dc2085b7610fe16e9be1cde6654f34d365c13da1149b276c61`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `68243 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/abe09d01-7641-43c6-a3fd-4a246c917395.json`

### Market Selection
- Selected ID: `559687`
- Selected condition: `0xe06a7e94cf2fa8dc2085b7610fe16e9be1cde6654f34d365c13da1149b276c61`
- Selected question: Will Oprah Winfrey win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Oprah Winfrey, 2028 Democratic presidential nomination, 2028 Democratic primary, Democratic nominee 2028, US presidential election 2028`
- Queries:
  - Oprah Winfrey 2028 Democratic presidential nomination prediction market
  - 2028 Democratic nominee Oprah Winfrey odds
  - 2028 Democratic primary candidates Oprah Winfrey
  - Will Oprah Winfrey run for president in 2028
  - 2028 Democratic presidential nomination market

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Oprah Winfrey 2028 Democratic presidential nomination prediction market | 10 | 12 | news:ok(12), reddit:ok(0) |
| 2028 Democratic nominee Oprah Winfrey odds | 10 | 16 | news:ok(15), reddit:ok(1) |
| 2028 Democratic primary candidates Oprah Winfrey | 10 | 16 | news:ok(15), reddit:ok(2) |
| Will Oprah Winfrey run for president in 2028 | 10 | 21 | news:ok(15), reddit:ok(7) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| news | A way-too-early look at 2028 Colorado Democratic presidential primary - The Coloradoan | https://news.google.com/rss/articles/CBMirgFBVV95cUxQMkNEcUFCYWpDZnBvWFZ0YjJrbm51Ylg2ZVpvVmk5VWJkbzdPZVA4dWNLdk5tV1NZVjNaRXVwWlViLWVKQ2NlV0ctNG0tTExtMDlhVS1kTTFFb2Q2cW91LWZxbzFsNVZsaGkzTzJ6VEh2SzZSRFF3TTBiZHlwc2lZMFpvdERvX1V3ZEFfb0pidVcwUHc5NWNzd1lhQ091bmFzMG9YaDdwMW1jMEJLM0E?oc=5 |
| news | 2028 Democratic Presidential Nominee Odds & Predictions - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxONVB6UnBBdFFvbV9OX0dhMER5VHNLa1B5ZHlxdnphY2hEWGtLclU5d1BJTGthVkJDVHBhcktNRWJMcHp2SXFFak1oR2U1UUN4N2Nua1I0X21pVVJ2YlpVcG82QnNmS3VpM1VQc3dnVmtlUmZpY3lHYjZuVG1yQm1hYktsMA?oc=5 |
| news | Wide Open: A Look Ahead at the 2028 Democratic Presidential Race - New York Magazine | https://news.google.com/rss/articles/CBMiqgFBVV95cUxOcExYcDNZYjdrMmFxdDVwajJPUHZKRXpmZ2tyakVVbTR3VERhSGpaZW5XRHRRejZLek5qeGF5Qm1WRmptbG5FSjFkQVhnLWdHbVZSOW5fbnBLeG9lbVJoQnc2MWt6anBZbTFmNHJtRFRRN2c4SXhhbUFtN3NvektibFhtYlRYTi1Vd09jaGc2bFF4czVMMG9vTHNVSDlXd1pzSmNmR0MtYUZMUQ?oc=5 |
| news | Betting odds for 2028 presidential election revealed — here’s who the market says is most likely to be our 48th prez - N... | https://news.google.com/rss/articles/CBMilgFBVV95cUxPYjZNdUNCQTRnTTlFSG1FN3hpRWhqdVBrSnBLcjhWRVpwMjAwQ1p4MzEwUUR4LUhJbEhYWHlvUWRYdFM1aFNYVUJ6RjZoNjNseWV0RlpCYW51ZXdsNWJ1dVVRUXlrV3pIM0UwVjI5WENMUDBYSTVxRFY3R3JhTGU0elNJZHBnSVp4RDkwcEdIczBRTHBMUmc?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0020`
- Confidence: `0.6600`
- Edge: `-0.0055`
- Reasoning: Oprah Winfrey has extremely high name recognition and has occasionally been the subject of celebrity-presidential speculation, but there is no substantive evidence she is preparing to run for the 2028 Democratic nomination. Current 2028 Democratic field discussion focuses on elected officials and politically active figures such as Kamala Harris, Gavin Newsom, Gretchen Whitmer, Wes Moore, Josh Shapiro, AOC, and others. Oprah would be 74 in 2028, has never held elected office, and has historically shown no sustained interest in running. The market price of 0.75% is already very low, but still appears above a reasonable base-rate estimate. Because the edge is small in absolute terms and evidence is weak/early, no_trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.002,
  "market_probability": 0.0075,
  "edge": -0.0055,
  "confidence": 0.66,
  "reasoning": "Oprah Winfrey has extremely high name recognition and has occasionally been the subject of celebrity-presidential speculation, but there is no substantive evidence she is preparing to run for the 2028 Democratic nomination. Current 2028 Democratic field discussion focuses on elected officials and politically active figures such as Kamala Harris, Gavin Newsom, Gretchen Whitmer, Wes Moore, Josh Shapiro, AOC, and others. Oprah would be 74 in 2028, has never held elected office, and has historically shown no sustained interest in running. The market price of 0.75% is already very low, but still appears above a reasonable base-rate estimate. Because the edge is small in absolute terms and evidence is weak/early, no_trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Celebrities Fans Think Should Run for President",
      "url": "https://news.google.com/rss/articles/CBMikAFBVV95cUxOTVhEd19icnR1Q1ZnekxwY1ZMZjZNRDd3dFBUeWo2eDZVZGJaQUpGTWZoYTN1N0NNZ1BkUnhCSDN2Q3UyYzNmc3h1bHpBalBLdkNJbFpTU0ZjcFIwTDlzdHNhelcwTnNidTlxaTdPV0NQcmpWdjczLTh6dkJ0aXFNeW5uLVdYeGVkYk40NHRQbjE?oc=5",
      "summary": "Shows there is occasional public or fan speculation about celebrities running for president, which is the main category of evidence that could support an Oprah long-shot candidacy."
    },
    {
      "source": "news",
      "title": "US Election Odds: Taylor Swift for President in 2028? You Can Bet On It",
      "url": "https://news.google.com/rss/articles/CBMiigFBVV95cUxPa0xCd2YxeGtZTE16YzhoeTQyaXRhVUlQZGN6NkNLa0tPNXZQVXFfczlqNFI2UjlwNVRhcHFyME9oQjFueWFsNTNNV1ZZMjFETDN2X2FFY1hYM2ZxVGpyZ21qemdEZm1keFdEVHdaMlRDY3BlTXdndTlrZ1F0ZkhwdVFkc2VhcjVtT2c?oc=5",
      "summary": "Betting markets sometimes list celebrity candidates, indicating a tiny speculative path exists for non-politicians, though this is not specific...
```

## 25. Will LeBron James win the 2028 US Presidential Election?

- Top market ID: `561251`
- Condition ID: `0x836b850fc838195374862551a36f1c8691d96ff01e58b0a071f0fc1a0e357fb1`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `74135 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/39ce7444-921b-4be2-9fd4-1211da65e380.json`

### Market Selection
- Selected ID: `561251`
- Selected condition: `0x836b850fc838195374862551a36f1c8691d96ff01e58b0a071f0fc1a0e357fb1`
- Selected question: Will LeBron James win the 2028 US Presidential Election?
- Matches top market: `true`

### Search Plan
- Keywords: `LeBron James, 2028 US Presidential Election, United States presidential election 2028, LeBron James 2028 president, 2028 election winner`
- Queries:
  - LeBron James 2028 US Presidential Election prediction market
  - Will LeBron James run for president in 2028
  - 2028 United States presidential election candidates LeBron James
  - LeBron James president 2028 odds
  - 2028 US presidential election winner prediction market

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| LeBron James 2028 US Presidential Election prediction market | 10 | 15 | news:ok(15), reddit:ok(0) |
| Will LeBron James run for president in 2028 | 10 | 31 | news:ok(15), reddit:ok(20) |
| 2028 United States presidential election candidates LeBron James | 10 | 16 | news:ok(15), reddit:ok(1) |
| LeBron James president 2028 odds | 10 | 16 | news:ok(15), reddit:ok(1) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Presidential Election Winner 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMigwFBVV95cUxPZkxlbXBTTHNoQTNEOE9EVTJGTUtMbTEybmxKUldCLTlLQkg1SmFGZndjQXVGUFRGUzV0SzNydDdmSXBQS09XYXYxUjVSY0JxclBkYkVpTGlLS1N4UEloRlZ4QU1Pd2NLRlFSazl5SlE3MGlZVms3X1hyYUkzalNCX3pLQQ?oc=5 |
| news | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| news | Best Prediction Market Apps & Sites Ranked \| June 2026 - New York Post | https://news.google.com/rss/articles/CBMiZkFVX3lxTE5yNTVXdlc4T3QzYmJ3TWZJRWhYRUNsX3pwRm9kbEVXVEJjWjAyRHUwVkZuaXZPR3JhUjBYRzFPTWdObFlfcC1mYUwxOHBmV2JDY2hMcEgwY0IwYktjMEFsQmRMaHp2dw?oc=5 |
| news | 2028 Democratic Presidential Nominee Odds & Prediction Markets - Covers.com | https://news.google.com/rss/articles/CBMijwFBVV95cUxQU1huWWQwTnJrdzRPQW9USGF4SEpiN0t1VHlMU1AteHVUU085bHZrelFRNXNacFJnVUpvakI3TXJDTGwxTUZxbUtrWUxsRFNJYkV4cEJsZ3ZUSGE1VDJpM2NoLWVheW5FZHRsanJtX1JrV3g2SFNHajV6MDF5OHNtb3M4ZFJfSzBTbTdzVHY1bw?oc=5 |
| news | 2028 US Presidential Election Odds (Winner) - DeFi Rate | https://news.google.com/rss/articles/CBMifEFVX3lxTE5saTRjNEJqa2hnV0lwMDFacEhmNFM4YmlucmxSdXZpNFdhTWw0TW9RMzIwT2w4WTJJWXlXMHdJZkJCd0drN1lCMHdhSEYzRE44LU9yZF81VDdOdWxXVnNlU0F1cTBvRDY4bmd0WGlVNlZrM3pISGhlZGRZbm4?oc=5 |

### LLM Decision
- Action: `BuyNo`
- Probability YES: `0.0003`
- Confidence: `0.7400`
- Edge: `0.0062`
- Reasoning: LeBron James is legally eligible by age in 2028, but there is no credible evidence he is running, organizing a campaign, polling as a candidate, or appearing among serious 2028 Democratic or general-election contenders. The evidence instead points to conventional political figures such as Gavin Newsom, Kamala Harris, AOC, JD Vance, and other party candidates. Celebrity speculation exists in prediction markets, but LeBron winning the presidency would require him to enter politics, win or obtain a major-party nomination or viable independent path, and then win the general election. The market price of 0.65% appears too high for such a remote scenario.

LLM raw output excerpt:

```json
{
  "action": "buy_no",
  "probability": 0.0003,
  "market_probability": 0.0065,
  "edge": -0.0062,
  "confidence": 0.74,
  "reasoning": "LeBron James is legally eligible by age in 2028, but there is no credible evidence he is running, organizing a campaign, polling as a candidate, or appearing among serious 2028 Democratic or general-election contenders. The evidence instead points to conventional political figures such as Gavin Newsom, Kamala Harris, AOC, JD Vance, and other party candidates. Celebrity speculation exists in prediction markets, but LeBron winning the presidency would require him to enter politics, win or obtain a major-party nomination or viable independent path, and then win the general election. The market price of 0.65% appears too high for such a remote scenario.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Stephen A. Smith clarifies LeBron James beef, presidential campaign remarks",
      "url": "https://news.google.com/rss/articles/CBMijgFBVV95cUxQVzF2cHZnQVBjSzVIbzlmTEN3WDBieHlkSkd6V1I4SHR0UUQ4SC1PUXlKS0taN010TkVhcHNQVURWckVCNWxBcFVQdE82V1J6bWpvb3JyMzBjS3JSRTlfbDFzSzdLbXRtNTBacWtPVkZiSWpYNGhWTmp4Z3BqUDFhbnFlRV9Xc2NKUnQwQmFn?oc=5",
      "summary": "LeBron is mentioned in connection with presidential-campaign remarks, but the framing suggests commentary or joking rather than evidence of an actual campaign."
    },
    {
      "source": "news",
      "title": "President Elon Musk? Polymarket Traders Can’t Stop Betting On It.",
      "url": "https://news.google.com/rss/articles/CBMimgFBVV95cUxNMDF3eklCR0hLa05sUV9sV1o0S2VEOHQzT2dIVDJoN0FKMFY2NUFQMDF6ZndUX2E3X3VVQlFXSVFlT0NvUzVjRFd5Rld4SnNRT3FHUmFXUi1xZU9NYTQ1VlJnSjJoTlpzbjBZOEN3RFZmY3BGamdjeWIxWURHQzB3NDBsd21INWpJWDhQRWppNGxvREVadzNsamF3?oc=5",
      "summary": "Shows that traders sometimes speculate on celebrity or nontraditional presidential candidates, but this is not direct evidence for LeBron."
    }
  ],
  "opposing_evidence": [
    {
      "source": "news",
 ...
```

## 26. Will Bernie Sanders win the 2028 Democratic presidential nomination?

- Top market ID: `559679`
- Condition ID: `0x30cfb887558b20373a984da60c372fe5a90c0296aa6d8bb413a8aa7543846da2`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `61420 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/eb81c1c0-903c-4552-a3a7-368648978575.json`

### Market Selection
- Selected ID: `559679`
- Selected condition: `0x30cfb887558b20373a984da60c372fe5a90c0296aa6d8bb413a8aa7543846da2`
- Selected question: Will Bernie Sanders win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Bernie Sanders, 2028 Democratic presidential nomination, Democratic Party 2028, 2028 U.S. presidential election, Democratic nominee`
- Queries:
  - Bernie Sanders 2028 Democratic presidential nomination
  - 2028 Democratic presidential nominee Bernie Sanders
  - Will Bernie Sanders run for president in 2028
  - 2028 Democratic Party presidential nomination candidates
  - Bernie Sanders 2028 presidential election

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Bernie Sanders 2028 Democratic presidential nomination | 10 | 30 | news:ok(25), reddit:ok(20) |
| 2028 Democratic presidential nominee Bernie Sanders | 10 | 23 | news:ok(15), reddit:ok(20) |
| Will Bernie Sanders run for president in 2028 | 10 | 28 | news:ok(15), reddit:ok(20) |
| 2028 Democratic Party presidential nomination candidates | 10 | 23 | news:ok(15), reddit:ok(20) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Democratic Presidential Nominee Odds for 2028 - Federal News Network | https://news.google.com/rss/articles/CBMiiAFBVV95cUxPbUZ3RVgyVnY4eDhtVWZsUy1BU2QtTEE0U1FhZUFNaTBYOVpOSnN0LXpmYVFEODlXdF9lS2J0UWFmY1ZucWpveWJwSlhuNG1CZERsaVhYVUwwLWFrNlRHbzlZbGlsS19ya1J0eDJuVEhWalBEb0dxYi04NWpBYXVBekZWa25TU1dB?oc=5 |
| reddit | The 2028 Democratic presidential primaries are a rematch between Joe Biden, Bernie Sanders, and Elizabeth Warren. Who wi... | https://www.reddit.com/r/YAPms/comments/1k6rk15/the_2028_democratic_presidential_primaries_are_a/ |
| news | AOC Presidential Chances After JD Vance Makes 2028 Prediction - Newsweek | https://news.google.com/rss/articles/CBMiiwFBVV95cUxNTmU4el9lbUpfYktmaHdpN1pfRVpOYll3TWplT0s1WF9kU0d1Ylh2a19NU1I0ck51N2NEc2UwdjRRamowZXBUbE5pOWxtaVdfLXFHdHZUZEloNFJmWm9vazA0WDJtTXg3OFBkZ2t0NXF4bmZMMWVpcEgyZUpUTDhZTGozLVhsRGVMdkJB?oc=5 |
| news | Michigan Democratic Senate primary carries 2020 echoes : From the Politics Desk | https://www.nbcnews.com/politics/politics-news/michigans-democratic-senate-primary-carries-2020-echoes-politics-desk-rcna352317 |
| news | Will the Mamdani effect make 2028 the year of the leftwing president? - The Guardian | https://news.google.com/rss/articles/CBMipAFBVV95cUxNU0ZvVFRhNXJHZ2E2ejVjaXpyLXJaSmJNaVVBejZzam16M2N0cGJQSVQyeEdBQ0NoeTBrMzhWNnpjVVUySW1PY0hJWDh4WDFsYVZJVFNrMHE1czZmWDRtZURNUndlamVRc0g4UHlBc0NZdER4dm1JX1NLb2NqcmhhdXJGSDVzT1RkV3VBUVNNT0NNeDFrdmhQTXhDQVVvS0U1Vi1nMg?oc=5 |

### LLM Decision
- Action: `BuyNo`
- Probability YES: `0.0020`
- Confidence: `0.8600`
- Edge: `0.0055`
- Reasoning: Bernie Sanders is extremely unlikely to win the 2028 Democratic nomination. He will be 87 in 2028, has publicly indicated he does not expect to run, and current reporting frames him as exiting presidential politics while progressives debate successors such as AOC and other younger figures. The market price is already very low, but still appears above a realistic probability given his age, prior statements, and the emerging 2028 field.

LLM raw output excerpt:

```json
{
  "action": "buy_no",
  "probability": 0.002,
  "market_probability": 0.0075,
  "edge": -0.0055,
  "confidence": 0.86,
  "reasoning": "Bernie Sanders is extremely unlikely to win the 2028 Democratic nomination. He will be 87 in 2028, has publicly indicated he does not expect to run, and current reporting frames him as exiting presidential politics while progressives debate successors such as AOC and other younger figures. The market price is already very low, but still appears above a realistic probability given his age, prior statements, and the emerging 2028 field.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Progressives split on successor as Sanders rules out 2028 bid - MSN",
      "url": "https://news.google.com/rss/articles/CBMi9AFBVV95cUxNS3l2dHpjZVdiaHRuZlhKNTVUaEpqTUJSeUxXRXlXQVA0cU10LVF0aTV3S18xc2Y5MEpjOTJieVpvMjdGYU5yRWU4QzN4THA5RnNTdzl2UUt3d28yMERwUjBZZWJhNmFoWjh6eGFrd2tXdmw1U2xHeU9iUWpMTHZVNzAyV0NOUlZjbzZMVG1tamNKbjRJUS1UM1d1UDRfcVRURjZBUFZrbE1OTDlKWWFEbWR6WjJ4ZTAtaFh4dUJtd1JxRkNpVDAxOE1NNHQ1ZWxnRWQwN1oyeVR4Q2JkRENWdWdfSVlmWG9oNTQ2ZTFsMEtCYlY0?oc=5",
      "summary": "Headline states Sanders has ruled out a 2028 bid, with progressives debating who should succeed him."
    },
    {
      "source": "news",
      "title": "Bernie Sanders on possible 2028 bid: ‘I suspect that’s not going to happen’ - Washington Examiner",
      "url": "https://news.google.com/rss/articles/CBMikwFBVV95cUxOT3hFOXg4TkZ4WDg3ZHZ6TGdYV18yYmZyMGlIMHJObVQ4NHdWcm9UaGlVeXRnZWxZM2dnb0VROWJkRWNVdVVXQTF5aTd3Wm5TbVAwVnJsZTVmLUp1YkxiQVJPVE1WZHNSY05NUkdUTnBNV3V2b0R1UWNTeWczZ3N3M1dCTnpzYXYzVGhxOUY5TGVLX1U?oc=5",
      "summary": "Sanders directly suggested a 2028 presidential run is unlikely."
    },
    {
      "source": "news",
      "title": "Bye bye, Bernie? Socialist Sanders is reshaping the Democratic Party in his image in final political act - Washington Examiner",
      "url": "https://news.google.com/rss/articles/CBMiowFBVV95cUxOU0ZWZU91Y1dMZS1LZVI1b...
```

## 27. Will Chelsea Clinton win the 2028 Democratic presidential nomination?

- Top market ID: `559684`
- Condition ID: `0xf2e51acfbb6d0414dc2ace81b7dc2af7c165e443dcb91f6caa7aab6d6ab4f06d`
- YES/NO price: `0.0085` / `0.9915`
- Duration: `55411 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/f0482bf6-8d0b-4736-94b2-47a5b839b027.json`

### Market Selection
- Selected ID: `559684`
- Selected condition: `0xf2e51acfbb6d0414dc2ace81b7dc2af7c165e443dcb91f6caa7aab6d6ab4f06d`
- Selected question: Will Chelsea Clinton win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Chelsea Clinton, 2028 Democratic presidential nomination, 2028 Democratic primaries, Democratic Party presidential nominee, 2028 U.S. presidential election`
- Queries:
  - Chelsea Clinton 2028 Democratic presidential nomination
  - Chelsea Clinton running for president 2028
  - 2028 Democratic presidential primary candidates Chelsea Clinton
  - Democratic Party 2028 presidential nominee odds Chelsea Clinton
  - Chelsea Clinton 2028 election campaign

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Chelsea Clinton 2028 Democratic presidential nomination | 10 | 15 | news:ok(15), reddit:ok(0) |
| Chelsea Clinton running for president 2028 | 10 | 15 | news:ok(15), reddit:ok(0) |
| 2028 Democratic presidential primary candidates Chelsea Clinton | 7 | 7 | news:ok(7), reddit:ok(0) |
| Democratic Party 2028 presidential nominee odds Chelsea Clinton | 8 | 8 | news:ok(8), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| news | 2028 Democratic Presidential Nominee Odds & Predictions - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxONVB6UnBBdFFvbV9OX0dhMER5VHNLa1B5ZHlxdnphY2hEWGtLclU5d1BJTGthVkJDVHBhcktNRWJMcHp2SXFFak1oR2U1UUN4N2Nua1I0X21pVVJ2YlpVcG82QnNmS3VpM1VQc3dnVmtlUmZpY3lHYjZuVG1yQm1hYktsMA?oc=5 |
| news | Chelsea Clinton - City & State New York | https://news.google.com/rss/articles/CBMiggFBVV95cUxNTTRHMWZKbGdRaDBhYUZacWFlQ0ZwdnhPVk1LQmdZMDhfUmZIYmM3OG5zT05meWJQWXRMZzkxZ3lubFppd0FlbGU0NHNTMWxfdUJxSWs1eFo0Z1lIVFF5UHZ4N2tZNXM4R0dGd1VzWWFRRlFIOVRXMHBDOUZOREtRN1JR?oc=5 |
| news | Could Chelsea Clinton become US president? - The Week | https://news.google.com/rss/articles/CBMidkFVX3lxTE94d1owWWhDWVpYWWx3ZTRQWnBXb25UbG1GWUFpbVJQXy00VzJ4Q2JBYXloVnRNanRRZ3J2YTdoYXZQNVVQeU51WnJDVVhwbG05QzR6eG5mc1oyZ3hNaEJGRVRQYnZjbXRHY09iTF9xeFNGWlpMbWc?oc=5 |
| news | Chelsea Clinton will testify to her mother’s credentials in DNC introduction - The Denver Post | https://news.google.com/rss/articles/CBMic0FVX3lxTE9HY1hYWEhLbVhtdXFGZDhYZFh3UlZMQnJ2WW43VzZFZk12ZjlkTGVJcnFFZDRMYWlEVUpwdndpR0Z0YkRuUGRQWkNFN1pvT1QzRXNMeldpX05Hc3NLNDVkQTgwSmJxcC0tU1F3a0VwT0hDSkE?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0020`
- Confidence: `0.6200`
- Edge: `-0.0065`
- Reasoning: Chelsea Clinton has national name recognition and occasional public political commentary, but there is no meaningful evidence she is preparing a 2028 presidential campaign. She has never held elected office, reportedly passed on a congressional bid, and current Democratic 2028 discussion centers on other active politicians. The market price of 0.85% looks high relative to her apparent political trajectory, but the absolute edge is small and the evidence is indirect, so no_trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.002,
  "market_probability": 0.0085,
  "edge": -0.0065,
  "confidence": 0.62,
  "reasoning": "Chelsea Clinton has national name recognition and occasional public political commentary, but there is no meaningful evidence she is preparing a 2028 presidential campaign. She has never held elected office, reportedly passed on a congressional bid, and current Democratic 2028 discussion centers on other active politicians. The market price of 0.85% looks high relative to her apparent political trajectory, but the absolute edge is small and the evidence is indirect, so no_trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Could Chelsea Clinton become US president? - The Week",
      "url": "https://news.google.com/rss/articles/CBMidkFVX3lxTE94d1owWWhDWVpYWWx3ZTRQWnBXb25UbG1GWUFpbVJQXy00VzJ4Q2JBYXloVnRNanRRZ3J2YTdoYXZQNVVQeU51WnJDVVhwbG05QzR6eG5mc1oyZ3hNaEJGRVRQYnZjbXRHY09iTF9xeFNGWlpMbWc?oc=5",
      "summary": "Chelsea Clinton has been discussed as a possible future political figure, reflecting some residual dynasty/name-recognition value."
    },
    {
      "source": "news",
      "title": "Don Jr. Loses Temper After Chelsea Clinton Calls President Out For ‘Wrecking’ White House - HuffPost",
      "url": "https://news.google.com/rss/articles/CBMiqwFBVV95cUxNLXE3WmJiQWlya1Q5LUs5SXY4Z0hJeGxkUENQaVRuUXY2anpwX29sR2VXMlprWnZhXzJRTWJmaTRESWVTODMxaUNVcDBRS3NJMUV4Z1RaUHh2WGVNTXZncEFuYjBPdkNvNFV5V1BwOGczVTdtYzF2cURCTGhtcUNDYXVYSm1fc1ZsWml2ay1KZXhhSTdPSjF0Zk5UeDhZUW1wWTZEV3NBWHp1WUHSAbABQVVfeXFMTWFJM2hnNmluOUtHWTIyWjNESGJrWkIzQmlpQ3AxUHRrd01JaGJGRkozRHVEajFIeGl1dUhsSWowSC0zRkNYWlV6T0hrT25QNUFGMDhXdDA5UG5GU0JMU1FMMnZzelpnbHd3c2kxa0xZWG1TUVJVLU1WVUQzeGpqUXZZSVRybGNETUlLSzdELV9jVks0RjI5V0pZYXpQS2hoQ1hCU0JuYl9hY2dBTmFydGM?oc=5",
      "summary": "She remains politically engaged enough to generate partisan media coverage, but this is far short of evidence of a presidential run."
    }
  ],
  "oppos...
```

## 28. Will Andrew Yang win the 2028 Democratic presidential nomination?

- Top market ID: `559688`
- Condition ID: `0x450810ae738a0ff820d3248f2b24937f63fb8c8cf422ed2a915125adb4d9d3c8`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `81418 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/129fdfac-5ef6-4ba2-8868-d2a29be82b6e.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559688`
- Selected condition: `0x450810ae738a0ff820d3248f2b24937f63fb8c8cf422ed2a915125adb4d9d3c8`
- Selected question: Will Andrew Yang win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Andrew Yang, 2028 Democratic presidential nomination, Democratic Party primary, 2028 U.S. presidential election, Yang 2028`
- Queries:
  - Andrew Yang 2028 Democratic presidential nomination
  - Will Andrew Yang run for president in 2028
  - Andrew Yang 2028 Democratic primary odds
  - 2028 Democratic presidential nomination candidates Andrew Yang
  - Andrew Yang presidential campaign 2028

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Andrew Yang 2028 Democratic presidential nomination | 10 | 19 | news:ok(15), reddit:ok(4) |
| Will Andrew Yang run for president in 2028 | 10 | 32 | news:ok(15), reddit:ok(20) |
| Andrew Yang 2028 Democratic primary odds | 10 | 10 | news:ok(10), reddit:ok(0) |
| 2028 Democratic presidential nomination candidates Andrew Yang | 10 | 16 | news:ok(15), reddit:ok(1) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| reddit | Forward with the Reform Party! - Hypothetical Scenario Idea? | https://www.reddit.com/r/imaginaryelections/comments/157jz4o/forward_with_the_reform_party_hypothetical/ |
| news | Andrew Yang launches mobile network to combat phone addiction, talks shutdown and 2028 Democratic primary - ABC7 Bay Are... | https://news.google.com/rss/articles/CBMizgFBVV95cUxQVVhxY19EWmRmc3V0alFLUm9aSVVOQUt1X3hGYUlNZ3Z1OHgxSDZFekpXdHVRUzNlSVo1UEwwZE1ZNkVpem43UHc5aEp3UG5jbUNmeEdPUWVEMERxUVFKcDJhOTVrUlhWOGFhN0RaUVBmTE1CM2FIQi1ScUZ5S1MzQzh5YmhKTnR1RnFOcjQtbFVDbmQ1V3FQMk16NzF4TGtjNi1yZXJzLWZFX21uZjdCQk5lSFpyR1BxRTNhZDBUeHZET09oRUUwYWdoel9KZ9IB0wFBVV95cUxOMUZCLVEyWHl0blBVMjVYM3dpUVloOGJLOTl0c0EzOFk0VDVFVml5eldzcjdNa3M4SnVpUEpEUzYyY2dNTDh0Y250cXc1dXpwaFRBWDdWQ1FST0dqTGFRZHZ3QVdxcXAwUl85RVN1VmUwREhKTGNFclp3alNqNUlWdHFFTVV5YjBsdVJJWVNyb1NJWU1kQlRJdkRwMTI5QW5NSzI5MzVZTlNkbE1uVWZ0UHdhTnJ2VmdILVNJa3JHRW5Zck16bnFFOG84UVg4TW95WElZ?oc=5 |
| news | Andrew Yang Calls Out Silicon Valley, Democratic Leaders over AI and 2024 in conversation at Manny's in San Francisco - ... | https://news.google.com/rss/articles/CBMiyAFBVV95cUxPaEpWM1VlVGU5YVN4clU5T2hBcGpCZVZqOUZKQ0ZTZExvV0xjMl9zSWUzSmdVQXIxMGJNU3pYc0ZRTFYxMUJJcFhKQ1FjUlYyb1MtVVd0TmlWX3JpVHE5djV0c3hwc0U1UnB3TXk4ZzRKZnFxQXo3VzE3a1hEdUlfdkVwa3g2LWxqcG9tQWpaWHh6Vlc4aDNsTGRUVU53LWxMa01nZkhhM2RoSHdlczkyeC0tbEtmTWc1RTVvYVFacFRual92MlJ2eNIBzgFBVV95cUxNTTNOYW1ZN24zN3I5bmVZV1pEN3ZXaGlyVkw1aFZrU0ljRlJNZmxSS04zd2pKWXFoSGRwR2hLdjE3RklHOFNRN2k5aV9IcnhpYV9lbnJyLUg4ZEROaUlaaFFKOF80amVtWFFnSHBoeGtpUjdaSEtUU2lWcjBpRk85SWJ2cmdCZ3lBcVZUaFlLaTIyOGh2dFJZamlXNWN3VkN1R3BvTVgzOXFldG56elVrYy1iZjJoM0tEc0Jyc1VxQmpTTk9XVEI4T2E1VWlmZw?oc=5 |
| news | 2028 Democratic Presidential Nominee Odds & Predictions - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxONVB6UnBBdFFvbV9OX0dhMER5VHNLa1B5ZHlxdnphY2hEWGtLclU5d1BJTGthVkJDVHBhcktNRWJMcHp2SXFFak1oR2U1UUN4N2Nua1I0X21pVVJ2YlpVcG82QnNmS3VpM1VQc3dnVmtlUmZpY3lHYjZuVG1yQm1hYktsMA?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0030`
- Confidence: `0.5500`
- Edge: `-0.0035`
- Reasoning: Andrew Yang appears to be keeping himself in the 2028 conversation and has media attention around AI, the Democratic Party, and a possible run. However, his path to actually winning the 2028 Democratic nomination is extremely weak: he has not held major elected office, performed poorly in the 2020 Democratic primary and 2021 NYC mayoral race, left the Democratic Party to found the Forward Party, and is currently more associated with third-party/anti-two-party politics than Democratic coalition-building. The market price is already very low, and while my estimate is lower, the long time horizon and thin evidence make no_trade preferable.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.003,
  "market_probability": 0.0065,
  "edge": -0.0035,
  "confidence": 0.55,
  "reasoning": "Andrew Yang appears to be keeping himself in the 2028 conversation and has media attention around AI, the Democratic Party, and a possible run. However, his path to actually winning the 2028 Democratic nomination is extremely weak: he has not held major elected office, performed poorly in the 2020 Democratic primary and 2021 NYC mayoral race, left the Democratic Party to found the Forward Party, and is currently more associated with third-party/anti-two-party politics than Democratic coalition-building. The market price is already very low, and while my estimate is lower, the long time horizon and thin evidence make no_trade preferable.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Andrew Yang on a 2028 run for president, Elon Musk, and AI job cuts",
      "url": "https://news.google.com/rss/articles/CBMifkFVX3lxTE5pUjJpS1hfM2hNWE1MRl9iRUNya0w4NXk2VllQTjctUUF2TzQyMkNlYy1tYzFfOEZCTzRnT2wxbTc5c0lacDAxS0JocTVrd0pOVG40QUlIWEdJVjZ0TWM2OF9UNU9Ja0JsOUpuSjdRdjU4SGptUnJBS2xDbGRnUQ?oc=5",
      "summary": "Yang is publicly discussing a potential 2028 presidential run, keeping some possibility alive."
    },
    {
      "source": "news",
      "title": "The Relentless Andrew Yang",
      "url": "https://news.google.com/rss/articles/CBMijAFBVV95cUxQN1VqV2w2OW5VWk5rQVhNLWJpdEVOOWZfeURYQkhYUHp4TFhCZV9GNFNPYXBxMjlfWjE4SFcyMkFKVmJQRXgtTUE0bWViYlg5X1hZUVZrcWItajEzLW9TUHc1Tmh0NHp6dC1ibjJLRnNpdmtWa1cxWHlqLVo4Umx0VkxHSkdDRmtiYzNISQ?oc=5",
      "summary": "Profile coverage suggests Yang remains politically active and intent on influencing national politics."
    },
    {
      "source": "news",
      "title": "Andrew Yang launches mobile network to combat phone addiction, talks shutdown and 2028 Democratic primary",
      "url": "https://news.google.com/rss/articles/CBMizgFBVV95cUxQVVhxY19EWmRmc3V0alFLUm9aSVVOQUt1X3hGYUl...
```

## 29. Will Byron Donalds win the 2028 Republican presidential nomination?

- Top market ID: `561986`
- Condition ID: `0xd1747284d6048b2a3dcfbee489db405f36de18f9590197dd0e5c9f0c246bf050`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `180003 ms`
- Audit path: `n/a`
- Error: `market probe exceeded timeout of 180 seconds`
- Flags: `workflow_timeout`

### Market Selection
- No market selected.

### Search Plan
- Keywords: ``
- Queries:

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|

### Evidence Sample
| Source | Title | URL |
|---|---|---|

### LLM Decision

## 30. Will Hunter Biden win the 2028 Democratic presidential nomination?

- Top market ID: `559682`
- Condition ID: `0x1945a8b23e313ed7423b6b6fd556f9ab5578900376b565a61dc480a5f4f35d21`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `61369 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/7b60ce94-2d23-4f9e-98fe-edc70c12827a.json`

### Market Selection
- Selected ID: `559682`
- Selected condition: `0x1945a8b23e313ed7423b6b6fd556f9ab5578900376b565a61dc480a5f4f35d21`
- Selected question: Will Hunter Biden win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Hunter Biden, 2028 Democratic presidential nomination, 2028 Democratic primaries, Democratic nominee 2028, US presidential election 2028`
- Queries:
  - Hunter Biden 2028 Democratic presidential nomination
  - Hunter Biden 2028 presidential campaign
  - 2028 Democratic presidential nominee Hunter Biden
  - Democratic Party 2028 presidential candidates
  - Hunter Biden political ambitions 2028

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Hunter Biden 2028 Democratic presidential nomination | 10 | 17 | news:ok(15), reddit:ok(2) |
| Hunter Biden 2028 presidential campaign | 10 | 30 | news:ok(15), reddit:ok(18) |
| 2028 Democratic presidential nominee Hunter Biden | 10 | 24 | news:ok(25), reddit:failed(0) |
| Democratic Party 2028 presidential candidates | 10 | 15 | news:ok(15), reddit:failed(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Gavin Newsom gambles on Joe Biden in hunt for 2028 presidential nomination— but still has to clear the Kamala Harris hur... | https://news.google.com/rss/articles/CBMifEFVX3lxTFB6MDZOWDdLdlNqdHMycGN0anZKTUdJRXZFR2NGQkk3cHpucDMzWTE3bE1wQjJteDE3UDF2a1BOb2pVNktuTnVvSkRPV2U2YnIwLUNDd0RHMDhTTG50ald4WWpsek1HaVA5MUt4TFZ2bFRLVTNKMU16QUZOblc?oc=5 |
| news | Hunter Biden hints at 2028 presidential run - The Telegraph | https://news.google.com/rss/articles/CBMilgFBVV95cUxPejZsZnpua09YY201cEEta3c0Mjl2aUxQTVl6d01EWlAzcFhfekxXQXFFWlExUDBhN0VaS0dWRE41RW80MGxUZ0RQekQ0eVpERXNHUGpjNWEtOXEweE40anVUSVhzYVZkX1lTbDVNMHVocENKQ1Vyb2szS1FhRjZkb0RycV9MNlNSM2ZZUnVNcnhVZVJIelE?oc=5 |
| news | Hunter Biden’s 3-letter response to a 2028 presidential run fuels speculation - NJ.com | https://news.google.com/rss/articles/CBMiuAFBVV95cUxPQlVkNXBMQXhjYUNPQllMVGpmd2RZQkp5bXBzbnRXMFIwQk1oVkVEYUJuZDBlU2FPT1N3VXpHNUIyM3djUVBLQVhHb0MzSnFmRlFiQlE4amxJYmlaNTJ4MTVwbjJqN1d0eGZmbXNWM0g2RzZ2bDBnQTRPN0h6dWdDanc0YmNLS1h0aTRuNUoxMEVsTFpubnBBaGhvN01hY2JHZEl6UjVZWmhGbUJvQUhWZ3o0YjBCYVZY0gHMAUFVX3lxTFBJOWxsR0NmMGFsOHUwamVJU2hlempvLWtESVZTRDBxVVNldy11dmtVSG15My1ub21uTGhKcTZWTUx0TVZySm9PQ2JUbHp6NDdrU1RtU3E2ZVZVT0pNZFloMHRMdnk5aEVzNkMtMU56andsTDk2RFhqbnBHYWd0eXZKeFFrZ1ZUSHViZk8wMmE4bUlkcEotdDNZc2RGZnd6a0hnTWFFOGhfaml4d0RuY1JzeGNwOXpVT3NQbkY5ckJwVXcwTmhjV080OUxPRQ?oc=5 |
| news | Hunter Biden Jokes About Being Gavin Newsom’s 2028 Running Mate - Newsweek | https://news.google.com/rss/articles/CBMiuAFBVV95cUxQSHNSY0xxTFcxMWl5c0hsb2ZOdFJWX2RmR1JqeWE0SG1kVkhERUpaMHFHVVJES0pteEN3NWxmR183blllY1hQenc3NERzZnFCSlVzU2lYTjR2THd2Z2w4Z3BObVRoZkZ4ZDNRdUdld0Y3QUtoY3M3SzBjWnJGOFJ5Qm5nMDhYOXRqSzBaTVkxSi1Wd2FrNjJiX0x4SGVYQldHamlNRFpCejN4NlNhQmlOcVBXWlQzeUpy?oc=5 |
| news | Hunter Biden Says He'd Run in 2028 With Gavin Newsom, But Only as VP - TMZ | https://news.google.com/rss/articles/CBMifEFVX3lxTE9kek5hMkxScFlMTmJLaTVxVXhNRXdPNEFPUGgtR0p0ZnJMZWpHMjJQVnRVSVcxcVVpX0lWN3BpZU40YnB4R0hLMEFTVjZTbFc3MGR2dl96REpVVnlTN0ZpTEdKcW9PZWR0V3JNb0txanU4bUwxeldBSGwyVkc?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0010`
- Confidence: `0.6200`
- Edge: `-0.0055`
- Reasoning: The evidence does not support a serious Hunter Biden path to winning the 2028 Democratic presidential nomination. Recent coverage appears driven by a provocative podcast comment and media amplification, but the key reports say he discussed running only as Gavin Newsom's vice-presidential partner, not seeking the presidential nomination himself. He has no elected-office base, is closely associated with major personal and legal controversies, and is absent from serious 2028 Democratic polling and candidate discussions, which focus on figures such as Gavin Newsom, Kamala Harris, and AOC. The market price of 0.65% is probably too high, but because the absolute price is tiny and evidence is mostly speculative/media-chatter, no_trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.001,
  "market_probability": 0.0065,
  "edge": -0.0055,
  "confidence": 0.62,
  "reasoning": "The evidence does not support a serious Hunter Biden path to winning the 2028 Democratic presidential nomination. Recent coverage appears driven by a provocative podcast comment and media amplification, but the key reports say he discussed running only as Gavin Newsom's vice-presidential partner, not seeking the presidential nomination himself. He has no elected-office base, is closely associated with major personal and legal controversies, and is absent from serious 2028 Democratic polling and candidate discussions, which focus on figures such as Gavin Newsom, Kamala Harris, and AOC. The market price of 0.65% is probably too high, but because the absolute price is tiny and evidence is mostly speculative/media-chatter, no_trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Hunter Biden hints at 2028 presidential run",
      "url": "https://news.google.com/rss/articles/CBMilgFBVV95cUxPejZsZnpua09YY201cEEta3c0Mjl2aUxQTVl6d01EWlAzcFhfekxXQXFFWlExUDBhN0VaS0dWRE41RW80MGxUZ0RQekQ0eVpERXNHUGpjNWEtOXEweE40anVUSVhzYVZkX1lTbDVNMHVocENKQ1Vyb2szS1FhRjZkb0RycV9MNlNSM2ZZUnVNcnhVZVJIelE?oc=5",
      "summary": "Some media framed Hunter Biden's comments as hinting at a possible 2028 political run, which is the main reason the market has any nonzero probability."
    },
    {
      "source": "news",
      "title": "President Trump says Hunter Biden could do well in 2028",
      "url": "https://news.google.com/rss/articles/CBMi3gFBVV95cUxQOHBudk9CeExoWWFCa0NXSHVOVng3M01IM0Rsalg0TjVrMXNCcEtEZGp3aVFscHBrMUg0b01zQzVuZGlYaXBGYnVmVjhfNWZwQXdRbHNfYVp4QmNwM2N2d0RwYmVvMzdXT1BPNmVvZ0F5dnJKbE1WbDk1R2N2VDUxWkEwTDF3MVFiNVA4R3hRZ0s5V2ZQemJGVjduc3NnWm9yREF3bzVhTVZFNGZwU0dWVUd1R0VieVlDLVAtbDJwcHhsbDFDeEhSZUNSZGRQdnR1X01maHAxTExHdWd5V0E?oc=5",
      "summary": "Trump's comments gave the idea additional attention, though ...
```

## 31. Will Hillary Clinton win the 2028 Democratic presidential nomination?

- Top market ID: `559677`
- Condition ID: `0x663b88d3a8f2341bb8d878709dc78632bcaf7512e577bd15521e5d8ed933efbc`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `66174 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/0a40b277-54a8-4a9d-9473-dba8adbd0196.json`

### Market Selection
- Selected ID: `559677`
- Selected condition: `0x663b88d3a8f2341bb8d878709dc78632bcaf7512e577bd15521e5d8ed933efbc`
- Selected question: Will Hillary Clinton win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Hillary Clinton, 2028 Democratic presidential nomination, 2028 U.S. presidential election, Democratic nominee 2028, Democratic primary 2028`
- Queries:
  - Hillary Clinton 2028 Democratic presidential nomination
  - 2028 Democratic nominee Hillary Clinton
  - Hillary Clinton running for president in 2028
  - 2028 Democratic primary candidates Hillary Clinton
  - prediction market Hillary Clinton 2028 Democratic nominee

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Hillary Clinton 2028 Democratic presidential nomination | 10 | 15 | news:ok(15), reddit:failed(0) |
| 2028 Democratic nominee Hillary Clinton | 10 | 15 | news:ok(15), reddit:failed(0) |
| Hillary Clinton running for president in 2028 | 10 | 15 | news:ok(15), reddit:failed(0) |
| 2028 Democratic primary candidates Hillary Clinton | 10 | 15 | news:ok(15), reddit:failed(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | 2028 Democratic Presidential Primary: Latest Polls - The New York Times | https://news.google.com/rss/articles/CBMijwFBVV95cUxPSUg2TUVZbERhNXlwUVNleEdVNkg5Q1ZLeGlCdzFtREVyYk5LNTF1b3QyNmFkZ1hRVGttMWM0SGczeXFLRU5OMWFNZHU2eXNtdml4NzRza2Vtd1Q4YWw0aUlvOWdOdTJoalhyWmpPNm1ZOEhaRnVtaGlWclo2U3NleWxBVjJNY29ocHB5ZTJfWQ?oc=5 |
| news | Democratic Presidential Nominee Odds for 2028 - Federal News Network | https://news.google.com/rss/articles/CBMiiAFBVV95cUxPbUZ3RVgyVnY4eDhtVWZsUy1BU2QtTEE0U1FhZUFNaTBYOVpOSnN0LXpmYVFEODlXdF9lS2J0UWFmY1ZucWpveWJwSlhuNG1CZERsaVhYVUwwLWFrNlRHbzlZbGlsS19ya1J0eDJuVEhWalBEb0dxYi04NWpBYXVBekZWa25TU1dB?oc=5 |
| news | A way-too-early look at 2028 Colorado Democratic presidential primary - The Coloradoan | https://news.google.com/rss/articles/CBMirgFBVV95cUxQMkNEcUFCYWpDZnBvWFZ0YjJrbm51Ylg2ZVpvVmk5VWJkbzdPZVA4dWNLdk5tV1NZVjNaRXVwWlViLWVKQ2NlV0ctNG0tTExtMDlhVS1kTTFFb2Q2cW91LWZxbzFsNVZsaGkzTzJ6VEh2SzZSRFF3TTBiZHlwc2lZMFpvdERvX1V3ZEFfb0pidVcwUHc5NWNzd1lhQ091bmFzMG9YaDdwMW1jMEJLM0E?oc=5 |
| news | The 2024 Democratic Presidential Primary Failed Miserably. I Have a Solution for 2028. - Slate Magazine | https://news.google.com/rss/articles/CBMilgFBVV95cUxQUkdIZF9KVVhONTFlbENYeTlTdW4wdl9nbXhRQTRMaldLdlV0cUtHekFrY3ZsR0Fud1JUeUxsdi1QZ1lFdFBoSzZaQXJvM2ZlcXRPSDRtOUFfelRKSFBNRzNocUx1czRUX2ZNZjJ3SC03VlBnRXNKYmpTVmlBYmdsWWVmWHRRRzNWeXRHMkxCOENoNmktbFE?oc=5 |
| news | What’s changed about the 2028 Democratic presidential field? Kamala Harris - CNN | https://news.google.com/rss/articles/CBMimwFBVV95cUxNOEpCbjRsdFhodVhlZWpBYWlTa2VXNGpuQ0padGhXSlBtUGl5ekFaZHJBVnE5YU5hcDZPbThjYzJBZE1pUlhEQ2gwNW1BekoxOHVXaE5ZV2t2T0dONUxWa0lqaVFNOUJyZ3o5MEtMTENmUG1zclZjb3dmeVoteXVjVVVqNGlwN25yYjcyQ25yaVlhRlZDQUNjZ1B1aw?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0030`
- Confidence: `0.6200`
- Edge: `-0.0045`
- Reasoning: Hillary Clinton winning the 2028 Democratic nomination remains extremely unlikely. The main pro-YES evidence is media speculation triggered by recent comments and a few opinion pieces arguing a comeback is conceivable. But there is no clear evidence she is preparing a campaign, and multiple reports frame her New Hampshire activity as unrelated to a 2028 run. She would be 81 in 2028, has already lost two presidential campaigns, and the early Democratic field appears focused on figures such as Kamala Harris, AOC, governors, and other newer candidates. The market price of 0.75% is higher than my estimate, but the absolute edge is small and evidence is speculative, so no_trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.003,
  "market_probability": 0.0075,
  "edge": -0.0045,
  "confidence": 0.62,
  "reasoning": "Hillary Clinton winning the 2028 Democratic nomination remains extremely unlikely. The main pro-YES evidence is media speculation triggered by recent comments and a few opinion pieces arguing a comeback is conceivable. But there is no clear evidence she is preparing a campaign, and multiple reports frame her New Hampshire activity as unrelated to a 2028 run. She would be 81 in 2028, has already lost two presidential campaigns, and the early Democratic field appears focused on figures such as Kamala Harris, AOC, governors, and other newer candidates. The market price of 0.75% is higher than my estimate, but the absolute edge is small and evidence is speculative, so no_trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Hillary Clinton 2028 comeback? What she just said has everyone talking - The Economic Times",
      "url": "https://news.google.com/rss/articles/CBMi3gFBVV95cUxOQWV2eDBzcWpKY1dXOEZDN3AzNE1TaFA3SzdsNEZuYWNOM0xPWWRsUnhDeEVRNkZ4MHlkS3hoa1V6NWQ4ajl2V21Td0lfb3BaTmgyeURmNzV3c180U2RkaDZBZDZWSmQ2N0pCRGU5NFA4WjVIenprZDJNb25QTU1vV2FTN3hlR1dPWE9URWk1bGVOdlFwRzVqV3BjMFhQcURqUEhBTnROb05DMktGTGl3dlYyampFdEswOU5BRzc0bUg3X242TDhTN2pfZmhFZGtFeGtSR25zRDFvYTVHOWfSAeMBQVVfeXFMTkhTZjNPc2x6bFlZQTduMGxRUHlLOEs4Vjl1anF2cG54NVZ4NjRwRFNxcnUyRjNvcGdMa2R3ckdfTkV3Wl92SE83eFU4OHJKS2NXanRkS0RTTWNUNXBBMERkc3dvNW1VbFhRbTN5S0VTcnJfVzFEYndBTFdHdG1NRTQ5bjhGYldXc1FkcWg2eVY0TWlDYzdaRW41aTVEQUFjMXk5Rk8xVHZWR1NTUkp3b3RvcG5XVlNsWEx0T0FrTE9MWl9nOWx1ZW8tZWgwM1UzU2d5SDlwZFlWbW9KOER1ek1sX28?oc=5",
      "summary": "Recent comments by Clinton generated renewed media speculation about a possible 2028 comeback."
    },
    {
      "source": "news",
      "title": "Hillary Clinton a 'plausible candidate' as she addresses rumors of 2028 presidential run - AOL.com",
      "url": "https://news.google.com/rss/articles/CBMiiwF...
```

## 32. Will LeBron James win the 2028 Democratic presidential nomination?

- Top market ID: `559681`
- Condition ID: `0x8b203037c7c0e21b500314f8398d2a8ea294b7ce1f4f9185f426425a3505bc45`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `57144 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/9e69a714-23d8-413e-9677-d188d49a37ec.json`

### Market Selection
- Selected ID: `559681`
- Selected condition: `0x8b203037c7c0e21b500314f8398d2a8ea294b7ce1f4f9185f426425a3505bc45`
- Selected question: Will LeBron James win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `LeBron James, 2028 Democratic presidential nomination, Democratic Party 2028, 2028 US presidential election, Democratic nominee`
- Queries:
  - LeBron James 2028 Democratic presidential nomination
  - LeBron James president 2028 Democrat
  - 2028 Democratic presidential nominee LeBron James
  - LeBron James political ambitions 2028 election
  - 2028 Democratic Party presidential nomination candidates

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| LeBron James 2028 Democratic presidential nomination | 10 | 15 | news:ok(15), reddit:failed(0) |
| LeBron James president 2028 Democrat | 10 | 15 | news:ok(15), reddit:failed(0) |
| 2028 Democratic presidential nominee LeBron James | 10 | 15 | news:ok(15), reddit:failed(0) |
| LeBron James political ambitions 2028 election | 8 | 8 | news:ok(8), reddit:failed(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| news | Vance says he believes AOC will be leading Democratic candidate in 2028 - CNN | https://news.google.com/rss/articles/CBMiaEFVX3lxTE1QNE5IMmxIcHRueVR4N1MtOXdnRXlOZVpyWkFxZTZXcmVVNUV1bTEwY2x6Q0FCYThDVjJYV21LbnpuRjJJMFB5VHZqc1FhdVdkUkhLQVZoSkctVUtFb2YxQU1wcWVxWWNT?oc=5 |
| news | 2028 Democratic Presidential Nominee Odds & Prediction Markets - Covers.com | https://news.google.com/rss/articles/CBMijwFBVV95cUxQU1huWWQwTnJrdzRPQW9USGF4SEpiN0t1VHlMU1AteHVUU085bHZrelFRNXNacFJnVUpvakI3TXJDTGwxTUZxbUtrWUxsRFNJYkV4cEJsZ3ZUSGE1VDJpM2NoLWVheW5FZHRsanJtX1JrV3g2SFNHajV6MDF5OHNtb3M4ZFJfSzBTbTdzVHY1bw?oc=5 |
| news | A way-too-early look at 2028 Colorado Democratic presidential primary - The Coloradoan | https://news.google.com/rss/articles/CBMirgFBVV95cUxQMkNEcUFCYWpDZnBvWFZ0YjJrbm51Ylg2ZVpvVmk5VWJkbzdPZVA4dWNLdk5tV1NZVjNaRXVwWlViLWVKQ2NlV0ctNG0tTExtMDlhVS1kTTFFb2Q2cW91LWZxbzFsNVZsaGkzTzJ6VEh2SzZSRFF3TTBiZHlwc2lZMFpvdERvX1V3ZEFfb0pidVcwUHc5NWNzd1lhQ091bmFzMG9YaDdwMW1jMEJLM0E?oc=5 |
| news | 2028 Democratic Presidential Nominee Odds & Predictions - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxONVB6UnBBdFFvbV9OX0dhMER5VHNLa1B5ZHlxdnphY2hEWGtLclU5d1BJTGthVkJDVHBhcktNRWJMcHp2SXFFak1oR2U1UUN4N2Nua1I0X21pVVJ2YlpVcG82QnNmS3VpM1VQc3dnVmtlUmZpY3lHYjZuVG1yQm1hYktsMA?oc=5 |

### LLM Decision
- Action: `BuyNo`
- Probability YES: `0.0010`
- Confidence: `0.7200`
- Edge: `0.0065`
- Reasoning: There is no evidence in the provided items that LeBron James is preparing a 2028 Democratic presidential campaign, seeking political office, building a donor/delegate operation, or being treated as a serious Democratic contender. Current discussion of the 2028 Democratic field centers on conventional political figures such as Gavin Newsom, Kamala Harris, AOC, Gretchen Whitmer, and Josh Shapiro, with some media speculation around Stephen A. Smith, not LeBron. A celebrity outsider run is not impossible, but winning the Democratic nomination would require a major public pivot and rapid political organization that is currently absent. The market price of 0.75% appears too high.

LLM raw output excerpt:

```json
{
  "action": "buy_no",
  "probability": 0.001,
  "market_probability": 0.0075,
  "edge": -0.0065,
  "confidence": 0.72,
  "reasoning": "There is no evidence in the provided items that LeBron James is preparing a 2028 Democratic presidential campaign, seeking political office, building a donor/delegate operation, or being treated as a serious Democratic contender. Current discussion of the 2028 Democratic field centers on conventional political figures such as Gavin Newsom, Kamala Harris, AOC, Gretchen Whitmer, and Josh Shapiro, with some media speculation around Stephen A. Smith, not LeBron. A celebrity outsider run is not impossible, but winning the Democratic nomination would require a major public pivot and rapid political organization that is currently absent. The market price of 0.75% appears too high.",
  "supporting_evidence": [],
  "opposing_evidence": [
    {
      "source": "news",
      "title": "Video Possible 2028 Dem presidential hopefuls head to National Action Network convention - ABC News",
      "url": "https://news.google.com/rss/articles/CBMiTEFVX3lxTE4xOG9wM3VkOWtnc2gtMXY3WFRCMHRaWnFMb2M1Zk4za0JrSjIzMF9DWm9GOEdSOE5nVG9tb3ExYlFQQ2YyLTd3Y1NpV3o?oc=5",
      "summary": "Coverage of possible 2028 Democratic hopefuls focuses on established political figures, not LeBron James."
    },
    {
      "source": "news",
      "title": "Vance says he believes AOC will be leading Democratic candidate in 2028 - CNN",
      "url": "https://news.google.com/rss/articles/CBMiaEFVX3lxTE1QNE5IMmxIcHRueVR4N1MtOXdnRXlOZVpyWkFxZTZXcmVVNUV1bTEwY2x6Q0FCYThDVjJYV21LbnpuRjJJMFB5VHZqc1FhdVdkUkhLQVZoSkctVUtFb2YxQU1wcWVxWWNT?oc=5",
      "summary": "Discussion of 2028 Democratic leadership centers on AOC and other politicians, indicating LeBron is not part of mainstream candidate speculation."
    },
    {
      "source": "news",
      "title": "Opinion | Newsom? Whitmer? Shapiro? 2024 Could Kill Their 2028 Dreams. - The New York Times",
      "url": "https://news.google.com...
```

## 33. Will Tim Walz win the 2028 US Presidential Election?

- Top market ID: `561247`
- Condition ID: `0xae70ab9bf1c3726fe430a2ba8b517697ae24e0f0ab554b876a5b521153068882`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `70980 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/4bfea0c2-68cc-4116-9409-76ba927d977b.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561247`
- Selected condition: `0xae70ab9bf1c3726fe430a2ba8b517697ae24e0f0ab554b876a5b521153068882`
- Selected question: Will Tim Walz win the 2028 US Presidential Election?
- Matches top market: `true`

### Search Plan
- Keywords: `Tim Walz, 2028 US Presidential Election, Democratic nominee 2028, US presidential election winner 2028, Tim Walz 2028 presidential campaign`
- Queries:
  - Tim Walz 2028 presidential election odds
  - Will Tim Walz run for president in 2028
  - Tim Walz 2028 Democratic nominee prediction market
  - 2028 US presidential election winner odds Tim Walz
  - Tim Walz presidential campaign 2028

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Tim Walz 2028 presidential election odds | 10 | 15 | news:ok(15), reddit:failed(0) |
| Will Tim Walz run for president in 2028 | 10 | 15 | news:ok(15), reddit:failed(0) |
| Tim Walz 2028 Democratic nominee prediction market | 10 | 15 | news:ok(15), reddit:failed(0) |
| 2028 US presidential election winner odds Tim Walz | 10 | 15 | news:ok(15), reddit:failed(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | 2028 US Presidential Election Odds (Winner) - DeFi Rate | https://news.google.com/rss/articles/CBMifEFVX3lxTE5saTRjNEJqa2hnV0lwMDFacEhmNFM4YmlucmxSdXZpNFdhTWw0TW9RMzIwT2w4WTJJWXlXMHdJZkJCd0drN1lCMHdhSEYzRE44LU9yZF81VDdOdWxXVnNlU0F1cTBvRDY4bmd0WGlVNlZrM3pISGhlZGRZbm4?oc=5 |
| news | Josh Shapiro 2028 Watch: Live Presidential Odds Tracker - PoliticsPA | https://news.google.com/rss/articles/CBMidkFVX3lxTE1lNGZERy1FbWpUV3lCd0Rza0U4THFyeHVSQkVQWkdscjNnVTVPTzBuSHdjTC13UlBZa1hSNnB5SVZITFJ6SUNVMm1tVVhGY1JvRm91RWc0d29waWlkaDVIOFEyS2Z6WnFwejdJcjBhNkpnVFh2OEE?oc=5 |
| news | Wes Moore and Tim Walz Go to a Fish Fry and Spatter 2028 Gossip Everywhere (Published 2025) - The New York Times | https://news.google.com/rss/articles/CBMimwFBVV95cUxPMXhETGo4R0IzN3RDcUtJZ1NfX2k0cFVyb3Zoc0pkalgxZzZoZHpkNnFJVmk3QnVxcks5OHkwdjdLeUFWdHVaa0VsRmFUUWVseDY2Uk9BcHg4T1BHV0RYdzdoU1dLeXBLdnkxbzl5V1hTUFlYXzZpRXdCSzdfaGt0NWZYUWdNLVlkYWRGZ3BmS0hYZXJGQ0Z6TUpvUQ?oc=5 |
| news | Gov. Tim Walz calls for less ‘rigid’ Democratic nominating calendar in future election cycles - Iowa Capital Dispatch | https://news.google.com/rss/articles/CBMizwFBVV95cUxNNEdSMmg3dXl6Y3V3M2tGQktpN3V2Y0h5NjJkZFY2TmlWa3R3eHF6Q2h4SVdST2RyTWlkTkd0Z3BIUFUwUHB5VUVCMlVvVExsSUdkR0pmcWlkSFRLMHk3THBTY2N2S0RXUUZWQ0E3ZFFsdTlxYWhoX3FBNkhKZEJwNkNHbmNCWEtWcDctcS1NWXZraThJZm1KdFhNU2p0STZRUURBRVA2eS1vR0dnMktLeXU2MkZPRlUzQS1COXEtSGJiVHRWdlZTa040MGZ6RjA?oc=5 |
| news | 21 Democrats who may try to succeed Trump in the 2028 presidential election - Fox News | https://news.google.com/rss/articles/CBMinwFBVV95cUxQUGtkMVplN2JwS1JBalRXZ0sxS3lnNjZqTWlBZ3VqQ0xNWnNValBwUEYwUDd5Yl9xbC1jS1BZYmd4QW15bEJoUlBPMVBGTFJZYlZCWDM0a0JmcmJlazRnYnZYWU1TZTM3bkR4dk9jUTNXRUd4cVN3blpudmU2VzZiUU9OdkRKOGU3bS1GOGk0bTFnTTcwcDVzNGlQUDNlNlnSAaQBQVVfeXFMT1VzSDNVYXFyTjhGT0VhMG14UkpCRnRQVnBxZi0tS2NwMFVDNmg2d1BycDBaZm5wT3dCeGMzMjUxSG9RV1dZWjI5cjVZOFVSNmtjbXpnN2xkNU8wcHRaU1JlY0Vwdm1TOUtqZkpBWnRYRGZ1RmFtcm5SWGFLU2FFSEJJcXJySkVIRk9lNzRORUNPaTl0S3FrN2xtR29OcDFTS1JlRTY?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0080`
- Confidence: `0.2800`
- Edge: `0.0015`
- Reasoning: Tim Walz has a nonzero 2028 path because he was the 2024 Democratic VP nominee, remains nationally known, is appearing at early-cycle Democratic events, and reportedly is not running again for Minnesota governor. However, the evidence mostly points to him being a long-shot: coverage describes a political fall, the 2028 Democratic field appears crowded, and current discussion/odds focus more on figures such as Kamala Harris, Gavin Newsom, Josh Shapiro, and Wes Moore. At a 0.65% market price, the market is already pricing him as a deep long-shot. My estimate is only slightly higher, and the evidence is weak and very early, so no_trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.008,
  "market_probability": 0.0065,
  "edge": 0.0015,
  "confidence": 0.28,
  "reasoning": "Tim Walz has a nonzero 2028 path because he was the 2024 Democratic VP nominee, remains nationally known, is appearing at early-cycle Democratic events, and reportedly is not running again for Minnesota governor. However, the evidence mostly points to him being a long-shot: coverage describes a political fall, the 2028 Democratic field appears crowded, and current discussion/odds focus more on figures such as Kamala Harris, Gavin Newsom, Josh Shapiro, and Wes Moore. At a 0.65% market price, the market is already pricing him as a deep long-shot. My estimate is only slightly higher, and the evidence is weak and very early, so no_trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Gov. Tim Walz's turn from vice-presidential candidate to dropping out of 2026 governor's race",
      "url": "https://news.google.com/rss/articles/CBMimwFBVV95cUxOSkYyMFVBc1Q3cXRKdzdZRXM1RjFYSzl3YS1SNm1mMHdSYlV0Y1AwMXVkZ3NfMGV3a2doQ0pVTXVobWRpclhnN1dVMDNOSVVGZDZYYUVCN19BUS1qRnBieWlZaHZXaXFTS2dHUUctR1BEa0hHS2RNcTByS1ozSXVZUk9XODV2bkFCN3lvRkp0R3dYc25ZMml6WFhERdIBoAFBVV95cUxPSDZGS0RIaFFFUmNrRmtEZXJRd1NScDNabXNfQmRMRmJRazY3empYM1dkeElMVEJSQzg0U1Q1ZXRKYUFuQjFUNy1pSlQxV3Jzb2tXbmFkR0ZkZFFOV3lmN1VPVEpIZDBDVElmRnVTdkFIUGhqaDlaeUhIYmc3Q1ZnMW0wSU51WmliaXB4QVFDR3pFOEdlTGNRWVF5YWdncTYz?oc=5",
      "summary": "Walz is reportedly not seeking another term as Minnesota governor, which could leave him available for national ambitions, though this alone is not strong evidence of a presidential run."
    },
    {
      "source": "news",
      "title": "Wes Moore and Tim Walz Go to a Fish Fry and Spatter 2028 Gossip Everywhere",
      "url": "https://news.google.com/rss/articles/CBMimwFBVV95cUxPMXhETGo4R0IzN3RDcUtJZ1NfX2k0cFVyb3Zoc0pkalgxZzZoZHpkNnFJVmk3QnVxcks5OHkwdjdLeUFWdHVaa0VsRmFUUWVseDY2Uk9BcHg4T1BHV0RYdzdoU1dLeXBLdnkxbzl5V1hTUF...
```

## 34. Will George Clooney win the 2028 Democratic presidential nomination?

- Top market ID: `559683`
- Condition ID: `0x822e61527476cabf98927e3aad385c5ecdae7086f945535f2c1fd9ae8dbfa46e`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `97453 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/53acfe3a-9afa-4f63-8f5f-a545c6c17792.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559683`
- Selected condition: `0x822e61527476cabf98927e3aad385c5ecdae7086f945535f2c1fd9ae8dbfa46e`
- Selected question: Will George Clooney win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `George Clooney, 2028 Democratic presidential nomination, 2028 Democratic primary, Democratic nominee 2028, US presidential election 2028`
- Queries:
  - George Clooney 2028 Democratic presidential nomination
  - George Clooney 2028 Democratic primary
  - 2028 Democratic presidential nominee George Clooney
  - George Clooney running for president 2028
  - 2028 Democratic nomination odds George Clooney

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| George Clooney 2028 Democratic presidential nomination | 10 | 15 | news:ok(15), reddit:failed(0) |
| George Clooney 2028 Democratic primary | 10 | 16 | news:ok(16), reddit:failed(0) |
| 2028 Democratic presidential nominee George Clooney | 10 | 15 | news:ok(15), reddit:failed(0) |
| George Clooney running for president 2028 | 10 | 15 | news:ok(15), reddit:failed(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | George Clooney and Nate Silver reveal their picks for future of Democratic party and frontrunners for 2028 - The Indepen... | https://news.google.com/rss/articles/CBMiuAFBVV95cUxPcV9DQWxBU2VsMGRLVmJQMnE0eVZsR0RKQk5ab0hhY3VMU3o3NTlZRlY0VWJWLWN0TXdUa1locklvTENLTWN4SUtVd0FYTXJpd2hTWlR0QjNWbGxlaGpkRURnblVDazNndnpsWDRvQzVwYVVacEMxNWRRc3NVN2otVXJSTjJLZGFzdTBoZDMwdmpfczJLd3BnWnVwS3lKWjJ3Z01ENXVMbVBnUjJpa25rd2VjekMzUnlB?oc=5 |
| news | George Clooney makes unconventional pick for 2028 Dem presidential nod - SILive.com | https://news.google.com/rss/articles/CBMitgFBVV95cUxPeEprUng3b1RFdUF5cWJoYzdqMzN4SWQ3VERzeVVyU3JILVdkclRSZmRxa1JiNnFTU1NFLXIwUXFDOVZ0X2xseVgyRDhUbjR2aDlVZTFkLU9TSF9KdHY2QkUyb0U1VjlQTndVX3BUT3VyQlBLUjJHR19CaFMtVGpYczFlNHFQYmVYTkZIRUlnTzZzY2NBckIxZmxTVVhoT1p6dVVsOW9kekI5d2t5Vlo0b1RrTTFqQdIBygFBVV95cUxOTGhyY1gtUHB1RWgzZzhsSmpXODhsek5RdlBKcnp4WERJQnVLNDRvME8wazF5RFN5R0poeVk0U1ZRd1Y3VWRVRVNrUzNLVVNRX0hISmVvaHVtOHNMSW1aVW5XS1RUeXAzU2NiRzYxRUhjTmJKY3NQUEd6WThpSnNXR2lSVWoxckVmVDduNGNMNEdDbFk4VEgtNjVyQ2lBWmNsNkU0ZTVzOVZ0cGVhSmQ0b29ibUNidk5qM2Nrc3ZiZGhEdWtQZGN5OGZB?oc=5 |
| news | Democrats could do worse than George Clooney for 2028 - Bleeding Heartland | https://news.google.com/rss/articles/CBMioAFBVV95cUxQckRzZ0NUa1BCQmN3Z1dsS2VWODV6UmVfc1J0Q0w0dFJwYzc3VUUzOGp6cFNrSjF0RGYwZVdpZ0FJcE9KeVh5TEhrS21BTGRibTBSREw3YlBUQ3ZZNW9SRlV5cmRzQVBrbGN2WkwtU0hqbkk3WEY5X2tfbUQ4SXJKWWgtamMyblJKRFN3YUdEWTJpcWtRTHFGdjFLQ3J2eTRi?oc=5 |
| news | 2028 Democratic Presidential Nominee Odds & Predictions - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxONVB6UnBBdFFvbV9OX0dhMER5VHNLa1B5ZHlxdnphY2hEWGtLclU5d1BJTGthVkJDVHBhcktNRWJMcHp2SXFFak1oR2U1UUN4N2Nua1I0X21pVVJ2YlpVcG82QnNmS3VpM1VQc3dnVmtlUmZpY3lHYjZuVG1yQm1hYktsMA?oc=5 |
| news | SUN \| George Clooney: Democrats could get behind Wes Moore for president in 2028 - WBFF | https://news.google.com/rss/articles/CBMitAFBVV95cUxONHJSX1RzQzY1YTJ4SjdnUk1nWUhlWHBwQ0M5RHlEa0V4QllNOVFKRFpzdS1nNEt1Y29JWWpXVFpKVlc2NG11WjB2Z01vSnROMEdNdmtMMzdVVlJRM2N4RkFiS2dxVnpBZDE3bFRmckxVUnVhMEl3ZmR6U1RzUmJkNEJUdjJ2MFRaTEhLbXg1eTJxdTZZaU4zMXJuQ01BcW5NRVBOM2hjM0RWa205NTVZejZUdU4?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0030`
- Confidence: `0.5800`
- Edge: `-0.0035`
- Reasoning: George Clooney is politically prominent and recently drew attention for Democratic Party commentary, but the evidence mostly shows him acting as a donor, commentator, and kingmaker rather than as a candidate. Multiple articles report him praising or effectively endorsing Wes Moore for 2028, not positioning himself to run. Celebrity-candidate speculation creates a nonzero tail risk, but there is no clear evidence of campaign infrastructure, donor outreach for himself, polling strength in a Democratic primary, or stated intent to seek the nomination. The market price of 0.65% is already very low; my estimate is lower, but the edge is small and highly uncertain, so no_trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.003,
  "market_probability": 0.0065,
  "edge": -0.0035,
  "confidence": 0.58,
  "reasoning": "George Clooney is politically prominent and recently drew attention for Democratic Party commentary, but the evidence mostly shows him acting as a donor, commentator, and kingmaker rather than as a candidate. Multiple articles report him praising or effectively endorsing Wes Moore for 2028, not positioning himself to run. Celebrity-candidate speculation creates a nonzero tail risk, but there is no clear evidence of campaign infrastructure, donor outreach for himself, polling strength in a Democratic primary, or stated intent to seek the nomination. The market price of 0.65% is already very low; my estimate is lower, but the edge is small and highly uncertain, so no_trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "George Clooney’s Political Ambitions Revealed After Joe Biden Fiasco — Report",
      "url": "https://news.google.com/rss/articles/CBMiswFBVV95cUxOV1FXZC1MUERLOXJCcWpBeTd6WDdkTFU0ekJ2RmZkamdMN01yd21KSlc1LVdEVjl0MldvRUMwMGxDdTBGcVJMMUVLY3FmTEVISEx1ejR6UUNpNFg5dUREb0dXeDZyTUxCUDJhUWg4TURscjNOY3dCTW4ya0NNbHp6SmlNNjlTT1VobjY2NkMwVjZ1RkJGNGtxRnBZXzZGR3FWbUxjQ3hVNnhhUlBidW40YjJFRQ?oc=5",
      "summary": "Suggests there is at least some media speculation about Clooney having political ambitions after his high-profile intervention in Democratic politics."
    },
    {
      "source": "news",
      "title": "Poll reveals Donald Trump would defeat George Clooney in 2028 matchup as speculation about actor’s politic",
      "url": "https://news.google.com/rss/articles/CBMimAJBVV95cUxPaW41YUtsdGxpS21uNVJjXzNqRlR6bTQ5R3lYVk1YWmIxQ3M4RHBOMkdtSkJTX01Yc3ZQNjFzdmg1akI3eWdiSGxRTHFZd0R4U0ZwT1A2eDRyRS1mT2Y2X2Z1WGVXWUtvN0VtVVRzdF9tUUZMS0hFekpCUEVCSG9KWlYzakJVemJuVExjSXhiZzhEZ3N6TXhyVnJsLXY1c1NEbWJZM1J3NUJSZzc3V2hWYmZLdEc0N0xsMmwtOFl4TkJJTHZoUkZNaWVfY2F2bW5Wb19rS3gxaHFCWHZVQWxoZWI4b2JCeWF3Q1pSVWxz...
```

## 35. Will Tim Walz win the 2028 Democratic presidential nomination?

- Top market ID: `559666`
- Condition ID: `0x3265b10daeb30dbcc3214bd02e488551d0a5d3028392f4152e4750b943fbfc91`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `91875 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/dd0e2da2-79ff-4870-99ad-84586d9d7209.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559666`
- Selected condition: `0x3265b10daeb30dbcc3214bd02e488551d0a5d3028392f4152e4750b943fbfc91`
- Selected question: Will Tim Walz win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Tim Walz, 2028 Democratic presidential nomination, Democratic Party 2028, 2028 U.S. presidential election, Democratic nominee`
- Queries:
  - Tim Walz 2028 Democratic presidential nomination
  - Will Tim Walz run for president in 2028
  - 2028 Democratic presidential nominee Tim Walz
  - Democratic Party 2028 presidential candidates Tim Walz
  - Tim Walz odds 2028 Democratic nomination

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Tim Walz 2028 Democratic presidential nomination | 10 | 21 | news:ok(25), reddit:failed(0) |
| Will Tim Walz run for president in 2028 | 10 | 15 | news:ok(15), reddit:failed(0) |
| 2028 Democratic presidential nominee Tim Walz | 10 | 22 | news:ok(25), reddit:failed(0) |
| Democratic Party 2028 presidential candidates Tim Walz | 10 | 23 | news:ok(25), reddit:failed(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | What’s changed about the 2028 Democratic presidential field? Kamala Harris - CNN | https://news.google.com/rss/articles/CBMimwFBVV95cUxNOEpCbjRsdFhodVhlZWpBYWlTa2VXNGpuQ0padGhXSlBtUGl5ekFaZHJBVnE5YU5hcDZPbThjYzJBZE1pUlhEQ2gwNW1BekoxOHVXaE5ZV2t2T0dONUxWa0lqaVFNOUJyZ3o5MEtMTENmUG1zclZjb3dmeVoteXVjVVVqNGlwN25yYjcyQ25yaVlhRlZDQUNjZ1B1aw?oc=5 |
| news | Gov. Shapiro lands in top tier of 2028 Democratic White House hopefuls, analyst says - PennLive.com | https://news.google.com/rss/articles/CBMiyAFBVV95cUxNZzlnWnNrNTNOQVBLYlR5Sm02ay1UZmE1d0sxellibGs3NmRvREQ4OHZxTGlkOWRKNndUb3Nva0xrUk9pVF9JbHlfNU9JSHZnNnRsQTdMMWpQTEExY2FnQzBpOVRjbHF6Uk9HR3E4WnJSamJsdnJ4NXZ2Q3Rvc3FXcDk0SEZkWnM4Y0FvWE03aDltZU5QZ2lJUzMwbnNQdG5jMjNocjRwbzBhMmVPU2gzOUxLeHJtZXJ5MDc5VlJKRUlZc1dyaWRiaw?oc=5 |
| news | Josh Shapiro 2028 Watch: Live Presidential Odds Tracker - PoliticsPA | https://news.google.com/rss/articles/CBMidkFVX3lxTE1lNGZERy1FbWpUV3lCd0Rza0U4THFyeHVSQkVQWkdscjNnVTVPTzBuSHdjTC13UlBZa1hSNnB5SVZITFJ6SUNVMm1tVVhGY1JvRm91RWc0d29waWlkaDVIOFEyS2Z6WnFwejdJcjBhNkpnVFh2OEE?oc=5 |
| news | Who Will Lead the Democratic Party in 2028? - Katie Couric Media | https://news.google.com/rss/articles/CBMijAFBVV95cUxPU0xweWdKTHVTc0V5elNoOEdoQXlSc2otc2c3Zl9QaHRMUnQxRWR2Z0hwQ3AyZUQ3UmVLdV9NNnJsaW1kb0FzNkpWa1VkYjBZdUVET1RKYm8wVzc5ZUJyaVZZdHROTFAtNWhZOTdEa3l2d0JNQXNTQWk2U2otZjJNUWRXN3hyQ0FlcWlZdA?oc=5 |
| news | Democratic governors, including potential presidential candidates, attend major L.A. fundraiser - Los Angeles Times | https://news.google.com/rss/articles/CBMiggJBVV95cUxNcXRmZ0EzSlBPdWh1V1JacVFicVVrUm5lSjZCT05VOWhIcVdDMkw5LW1saDRDcFNoSzIwemlfc1RYbkduUnZjOXpqbGRrcGg3SW5QY19wSnNFLTNBcF9KUnJEa0tKcnE2WDJWNnhvdEd0dEVwelFhWTk3eGRFcTBWdWp4ZjhIeGYtOFJ5elVsY3k3OGpBNGU5ZmQ4WHREXzlYa2lNa05nb1J0OWxuUnRWZU1OR3g0b2RDVE1zcmw3MFRoRm5LT25jMVA4eGxxSTlTT2ltbm5CNUlia2RRV0pLRE1sQUF4MC0tT05YYnhyNWxKNTZqMFZOUDFJempYMVFLU2c?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0100`
- Confidence: `0.3200`
- Edge: `0.0035`
- Reasoning: Tim Walz has a plausible but very remote path: he retains national name recognition from the 2024 ticket, appears to be staying active in national Democratic politics, and may be leaving Minnesota office in a way that could free him for 2028. However, the evidence also points to weak standing, a crowded field, and stronger attention around other Democrats such as Kamala Harris, Gavin Newsom, Josh Shapiro, Wes Moore, and others. The market price of 0.65% is low, but given the thin and mostly indirect evidence, the apparent edge is too uncertain to justify a trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.01,
  "market_probability": 0.0065,
  "edge": 0.0035,
  "confidence": 0.32,
  "reasoning": "Tim Walz has a plausible but very remote path: he retains national name recognition from the 2024 ticket, appears to be staying active in national Democratic politics, and may be leaving Minnesota office in a way that could free him for 2028. However, the evidence also points to weak standing, a crowded field, and stronger attention around other Democrats such as Kamala Harris, Gavin Newsom, Josh Shapiro, Wes Moore, and others. The market price of 0.65% is low, but given the thin and mostly indirect evidence, the apparent edge is too uncertain to justify a trade.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Gov. Tim Walz's turn from vice-presidential candidate to dropping out of 2026 governor's race",
      "url": "https://news.google.com/rss/articles/CBMimwFBVV95cUxOSkYyMFVBc1Q3cXRKdzdZRXM1RjFYSzl3YS1SNm1mMHdSYlV0Y1AwMXVkZ3NfMGV3a2doQ0pVTXVobWRpclhnN1dVMDNOSVVGZDZYYUVCN19BUS1qRnBieWlZaHZXaXFTS2dHUUctR1BEa0hHS2RNcTByS1ozSXVZUk9XODV2bkFCN3lvRkp0R3dYc25ZMml6WFhERdIBoAFBVV95cUxPSDZGS0RIaFFFUmNrRmtEZXJRd1NScDNabXNfQmRMRmJRazY3empYM1dkeElMVEJSQzg0U1Q1ZXRKYUFuQjFUNy1pSlQxV3Jzb2tXbmFkR0ZkZFFOV3lmN1VPVEpIZDBDVElmRnVTdkFIUGhqaDlaeUhIYmc3Q1ZnMW0wSU51WmliaXB4QVFDR3pFOEdlTGNRWVF5YWdncTYz?oc=5",
      "summary": "Walz reportedly dropping out of the 2026 Minnesota governor race could leave him available for national political activity before 2028."
    },
    {
      "source": "news",
      "title": "Wes Moore, Tim Walz urge for a fiercer Democratic party at famed Jim Clyburn Fish Fry",
      "url": "https://news.google.com/rss/articles/CBMinAFBVV95cUxQNUh1QUxjTDBORkt0RGx0aWJiRjQxYlhneVdaRWdhQlZDeWJreGlpcW93VUNVYjBhRmFTVjFSOEVKQ2RlLTBfc1dDYm5JYi1KamF3MU9DdEE4dXZyelVWVFJKZzgwNHFGVC1oZXVqOGl6MEh3SEZfQ3ZxMzFpVGpzZDdrWWl4ZUItRFpJM0RUdUlBRjVJRXNzQ3BGb2nSAaIBQVVfeXFMUE11S3o4cVhrSm0zQ0ExakNjaUhmV3g1ZFFxMGEzaVRNczlENnFuNll2...
```

## 36. Will Mike Pence win the 2028 Republican presidential nomination?

- Top market ID: `561995`
- Condition ID: `0x41c6341dd79903aca4bb0c29f5a7976946c3774d2fd72f38cbb7de7092144520`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `63411 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/0fc18baf-1123-49c6-b32c-5c07c14f19cc.json`

### Market Selection
- Selected ID: `561995`
- Selected condition: `0x41c6341dd79903aca4bb0c29f5a7976946c3774d2fd72f38cbb7de7092144520`
- Selected question: Will Mike Pence win the 2028 Republican presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Mike Pence, 2028 Republican presidential nomination, Republican Party, GOP primary, 2028 U.S. presidential election`
- Queries:
  - Mike Pence 2028 Republican presidential nomination
  - Mike Pence 2028 GOP primary odds
  - 2028 Republican presidential nomination candidates Mike Pence
  - Mike Pence running for president 2028
  - 2028 Republican primary prediction market Mike Pence

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Mike Pence 2028 Republican presidential nomination | 10 | 15 | news:ok(15), reddit:failed(0) |
| Mike Pence 2028 GOP primary odds | 10 | 13 | news:ok(15), reddit:failed(0) |
| 2028 Republican presidential nomination candidates Mike Pence | 10 | 22 | news:ok(23), reddit:failed(0) |
| Mike Pence running for president 2028 | 10 | 14 | news:ok(15), reddit:failed(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Top 2028 Republican Presidential Candidates Revealed: Poll - Newsweek | https://news.google.com/rss/articles/CBMilgFBVV95cUxOVk0xVFpsZXZLOWVaVTUteXdQeUZ3SXhtc0NUc2REVnc1czZqUFVLR2dYN0xrVVc0Q0NwX2FGYktZZU1kYmx4WjRlNHhic3ViaHZ1YXBhVDA4VFNXRE8xRHdMWjBTMFl5aC1WcDJ1SUNlUVM5ZldIR3BkSDd0X0N6czVKdHJoN054VWpaTlVSMk1lQXhoNmc?oc=5 |
| news | Analysis \| Ranking the 2028 Republican presidential contenders - The Washington Post | https://news.google.com/rss/articles/CBMiswFBVV95cUxNblp6MTJqekVrb0lJTm1sXzFub2tDR1lEN1dmRTUtLWp3R2VsZnZoOUtEeUVaT1ZSNnlaTUphUG9NU3NoV2tlaHprdGJnWHNoMjFkZ041dGtUM0NJVXJsa01xY2VuZnFrRk5SZTVsU1pBNG5BZnhadUpjUlltallZN2MzMGpwV2ZMRk5RS1pfa1Q3ZGYyei1nRmdmTzlmd2R1YzZINTlOR2V5TjVUUHBUZWJJbw?oc=5 |
| news | Succeeding Trump: 6 Republican potential presidential hopefuls to keep your eyes on in 2028 - Fox News | https://news.google.com/rss/articles/CBMitwFBVV95cUxPbEFJNURjNkZTS0J2VnU2WkxycEZITWlmR0lmRmFXUDFjeTQxNXVlVll2ZDJwX2EzY3pnUkprSXZHbHQ3VUx6Mk1GcmFLR3JQVy1Tek9LTEJvbmpKS2hfLVlkWUtnc1BsSkdLZVVvME4tMjlLM0EtY2tSRkpuRmlCbVR2MHJEek56dlcwSDQ5WGc3NC13RExDWkU2cThiWlZhMTI4SzFfUkVyWnF4TGFBWHdDSHppVTjSAbwBQVVfeXFMTnJMdlVQUm1IU0tTRGhXc1ZPaWRTZEhSWk9tM09wY3FzaVFjTXE5aDJDdU5iNUZQbFBfR0JtbWppY0FvdDZDbncwcVpmR05YY3FlWDgteTdxSzEtX0c1UzdCYmtWUzhINTlzSWxFeWhsY1dWUTFwT2ZKcHAxNC1nZkt0cUlvcmNSVk44SVVWQVA0aTk0UkhBM2lmNjdudnIxanp0OUo1UEF1NGp2T0ViaFJaMEtSdjhTWXZRYzA?oc=5 |
| news | Mike Pence eyes the future — as kingmaker, not candidate - MS NOW | https://news.google.com/rss/articles/CBMickFVX3lxTE5CMThSRUpXZHQ0SUUzLXRPa2ZNbzJjYXVscThfU3hJRUh3SS1QR0xzU1VFQjNhb1ZjRl9SemtuUm42YUxwRnZqQXg1ZUhHaHVmYURLZkNGaXl1RlVPT1hNTDRRdGNCTTdUWkZjN21mR20tUQ?oc=5 |
| news | Donald Trump Jr. leads Ron DeSantis for 2028 GOP nomination in latest odds from prediction markets - Florida Politics | https://news.google.com/rss/articles/CBMiqgFBVV95cUxPTDJ2Y013d05abml6WElReXpsVHFCck01cE8teU5MTklQVVZHcV9hMC1XX2ZIZGtvNDM4dkphbHgtWV9TcGlTZG5pREVEWktuemNnOG9DamZfQVlZeW1vaHUxc3JEd0JpeHFOcGhac3N6bjN0a1pTb1pOOU1fRlk0R1RidlN6cVYzYy1QNGU3dER2dm1uYjZfal9ZRl9WUGRlUTJIRmFlSE1WQQ?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0020`
- Confidence: `0.7200`
- Edge: `-0.0045`
- Reasoning: Mike Pence appears extremely unlikely to win the 2028 Republican nomination. Recent coverage frames him as a GOP elder/kingmaker rather than a candidate, and at least one headline says he is done running for president. The emerging 2028 field is dominated by JD Vance, Marco Rubio, Ron DeSantis, Donald Trump Jr., and other Trump-aligned figures, while Pence remains deeply out of step with much of the current GOP primary electorate after his break with Trump. The market price is already very low, so although the fair probability looks lower than 0.65%, the absolute edge is small and long-duration uncertainty favors no trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.002,
  "market_probability": 0.0065,
  "edge": -0.0045,
  "confidence": 0.72,
  "reasoning": "Mike Pence appears extremely unlikely to win the 2028 Republican nomination. Recent coverage frames him as a GOP elder/kingmaker rather than a candidate, and at least one headline says he is done running for president. The emerging 2028 field is dominated by JD Vance, Marco Rubio, Ron DeSantis, Donald Trump Jr., and other Trump-aligned figures, while Pence remains deeply out of step with much of the current GOP primary electorate after his break with Trump. The market price is already very low, so although the fair probability looks lower than 0.65%, the absolute edge is small and long-duration uncertainty favors no trade.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Gen. Michael Flynn says he will run for president if former Vice President Pence runs - National Desk",
      "url": "https://news.google.com/rss/articles/CBMi9wFBVV95cUxOMDNyQ2JkeFVQMEROSGtRaEpYb1VpSkV3TnQxNDFoNTFVek1mcnZvaFZLNnpCVlNkQ2hSR2ZnZnh2am82d1EwdUd4ZnJ4Yl9JYVJTeVpZRC1xTUZ0MnByTGlkUDhmYUotTF9SVTJTbDlzQ1hQM1NoU2h3X2V3YnFZM2o3OGxrNHhleUZaSHJxd0hzTGIzaGdROFhTLWJkemJZa3hkX3hyVTNxQk9CbklWZS1iTjhpX1hJcEJtbHpycmNmcXJtZ0tIamxHN1ZXaHpTSGVtelQ4SE9aLVNjU2hhQ1NGNTczVFgzd3o1MVpJQzRxZ2hDclhZ?oc=5",
      "summary": "The headline implies Pence running is at least being discussed as a possibility, though it provides no evidence he is likely to run or win."
    },
    {
      "source": "news",
      "title": "Is Mike Pence Running for President in 2028? What To Know - Newsweek",
      "url": "https://news.google.com/rss/articles/CBMid0FVX3lxTE1uNDBvY2tsZEZZU2Y0SlYySEhIdWVJU0xwRHp3TUlZM0gyeTg1amZvd1VHVkwxRXJOY3U2ZHk1ejBqTEI0TWlRaEpqQXhBRVljaHI5S1FvN1ROODhKMkE4akZTV3pBbmRRTVFJWkV1Wl9pTmhiZ1FV?oc=5",
      "summary": "Coverage of whether Pence might run leaves a small residual possibility, but does not indicate meaningful nomination strength."
    ...
```

## 37. Will Beto O’Rourke win the 2028 Democratic presidential nomination?

- Top market ID: `559689`
- Condition ID: `0x8ecd1d15e521b7d1020ad5596cc981c8764e9dcfbc3648f582e1a5138aee7185`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `70118 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/57ba3239-73da-45e7-a57e-9c805fe34041.json`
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
  - Will Beto O’Rourke run for president in 2028
  - 2028 Democratic presidential primary candidates Beto O’Rourke
  - Democratic Party 2028 presidential nominee odds
  - Beto O’Rourke presidential campaign 2028

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Beto O’Rourke 2028 Democratic presidential nomination | 10 | 15 | news:ok(15), reddit:failed(0) |
| Will Beto O’Rourke run for president in 2028 | 10 | 15 | news:ok(15), reddit:failed(0) |
| 2028 Democratic presidential primary candidates Beto O’Rourke | 10 | 15 | news:ok(15), reddit:failed(0) |
| Democratic Party 2028 presidential nominee odds | 10 | 15 | news:ok(15), reddit:failed(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Your 2028 Democratic Presidential Contenders! - The Liberal Patriot | https://news.google.com/rss/articles/CBMidEFVX3lxTE51MWYwbHI0ejlVQ1l6SERfTTJ3UnI2WVFvMXJoT0xfeDByQjVielBNVWZqLUd1N19ReHdoc2Z1d2Z1SVQxby1FbF9PTVZtSm14dXRRQ2hILWU0QWFFY0hSZWZwWDlEeFNrRUxIUGlEdFNZdXZB?oc=5 |
| news | 2028 Democratic Presidential Nominee Odds & Predictions - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxONVB6UnBBdFFvbV9OX0dhMER5VHNLa1B5ZHlxdnphY2hEWGtLclU5d1BJTGthVkJDVHBhcktNRWJMcHp2SXFFak1oR2U1UUN4N2Nua1I0X21pVVJ2YlpVcG82QnNmS3VpM1VQc3dnVmtlUmZpY3lHYjZuVG1yQm1hYktsMA?oc=5 |
| news | Beto O’Rourke holds town hall-style event in Philly - WHYY | https://news.google.com/rss/articles/CBMikgFBVV95cUxPWHBuQTUyQS1VcHRtdjdvOWwzbFcxMTFrZmh0akFWV2dZcXlKWHR2VmNLWVFqVXd0QWQ3WkZRdjhOVDNtaTJ2cDZ4bXloZWFsSmRSbXVvV2dpVzRTV1g5SGxCb3Q2LTh0Nnc3QmZZcXl6OEFQZFFuNkVtd2NmZl9hOEZWTkZYek5aUmtQaFFyYjcxZw?oc=5 |
| news | Nebraska Dems hosting Kentucky Gov. Andy Beshear, possible 2028 presidential candidate - Nebraska Examiner | https://news.google.com/rss/articles/CBMivgFBVV95cUxQVUhQendtdC1NVURhQ0dtbmxLV2Qzd0xwYTZ2YktIaHhzemxTWDZNY0xRSm5UbFRKY3M1ZVhwdzllZ3JJcE04eWFqR04xMFlHSlFqTDZna2RrREpaWWJscGNrS1oyeEZDT2ZBTkZDZldFbHhWQTBHNmg3N1AzN1BDMkppSExoWHl0QlZKNldtUjhyX1dZb0NaUGxPcGp1MlFmb1B3UDdqYkhpN3Q1RG5zOS1zRXJqWEE3cHBPcndB?oc=5 |
| news | Who Might Run for President in 2028? The (Very) Long List. - The New York Times | https://news.google.com/rss/articles/CBMijwFBVV95cUxPMmVkZi1DUlctX3Fuc3Z6TktxTnN0b1BIQ0tzODNuVFlVdnJCRE1EeXpVTkZ6QjZKd1NkRnEybmU4X2dQRGFTMUVRRTEzZkNjVWpaamhwZXRUTGJJalhPbjk1aGtuSlJuQ0ROb0FUcTJOYWFOUHRicWlkRURCOWo0ZE1NcWJnUFVmWHkwZ0lhdw?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0030`
- Confidence: `0.5800`
- Edge: `-0.0035`
- Reasoning: Beto O’Rourke remains politically active and retains some national name recognition, but the evidence does not show a serious 2028 presidential campaign forming. His repeated electoral losses, weak recent relevance in national Democratic politics, and absence from the top tier of 2028 contender discussions make a nomination highly unlikely. The market price of 0.65% is already very low; while my estimate is lower, the edge is small and the timeline is long, so no_trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.003,
  "market_probability": 0.0065,
  "edge": -0.0035,
  "confidence": 0.58,
  "reasoning": "Beto O’Rourke remains politically active and retains some national name recognition, but the evidence does not show a serious 2028 presidential campaign forming. His repeated electoral losses, weak recent relevance in national Democratic politics, and absence from the top tier of 2028 contender discussions make a nomination highly unlikely. The market price of 0.65% is already very low; while my estimate is lower, the edge is small and the timeline is long, so no_trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Former presidential hopeful Beto O’Rourke is coming to New Orleans Aug. 7 | The Latest | Gambit Weekly - NOLA.com",
      "url": "https://news.google.com/rss/articles/CBMi-gFBVV95cUxPQkUtVG00aEk3T3R4T29LSVRXT01XdjBJMEJ1eFc2YXc2M1VRSkxFYi1Xejhyb3hLRHVJSEcyQjdaZ1pUZUtrc1FXSUYyLW5KX2VFYlJJbDY0OG9NQzhOTGJ5dnlTZ2huVC1WS1RTNmFlYVdHci1Oc3pUYlZGc1dZdkJBenYwNUhSNnlxcTVBMGdXNkRFbi1lZ1kxb1ZCSmdNOHp2RERGSXhLT2tENWhMUlRERlZYeDVLWjJOVUJYX3J5eVlPZWItU0o0N2trd1NDZGN0SWpGeDlEakt4d2hIbW83MEVhVDg1RlFEc0IzTG45UWJIZThRRmNB?oc=5",
      "summary": "O’Rourke continues to appear at public political events, suggesting he remains engaged and visible."
    },
    {
      "source": "news",
      "title": "Will Beto O'Rourke run again? Here's what he said at a town hall in North Texas - WFAA",
      "url": "https://news.google.com/rss/articles/CBMi7wFBVV95cUxQekZSTi0wZ1RUZ1BUTTlnQjN6Y2JWa1VFUGFNSnZ5TGEyZFdwSHFHNlFmZU1vXy1rWENnSVVOcTNqa3AxT3ZHa25aQU9PWE9xaHN4LVNoM3JCVkN3SFNyMFptYVh0cFhkM3VCNjBQbXk3VDg5Yjk5ZXdHYzVtRGNTYTVtQ01wVUxKOThhWW1sY3hESmhiek5yb180cGVSVDhRaDQxd1JZbnlyN0F6NmR3TUJtMnlmVk9lM0NPR0hheFFpSnZNbXZFdFlXTjNjR1R0LTdvc1hiem03Tl9leUZ3UXVFN01ldFdfRW8zdXJNcw?oc=5",
      "summary": "Coverage of whether O’Rourke might run again indicates continued interest in his political future."
    },
    {
      ...
```

## 38. Will Kim Kardashian win the 2028 Democratic presidential nomination?

- Top market ID: `559690`
- Condition ID: `0x0f8ef3cc906ba7ba94a44724738df44bdd5f73e59e40c9c8b4ff8569e349643c`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `56930 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/af84de26-4d9f-402b-bab5-8b0862f6c584.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559690`
- Selected condition: `0x0f8ef3cc906ba7ba94a44724738df44bdd5f73e59e40c9c8b4ff8569e349643c`
- Selected question: Will Kim Kardashian win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Kim Kardashian, 2028 Democratic presidential nomination, 2028 Democratic primaries, Democratic Party nominee 2028, US presidential election 2028`
- Queries:
  - Kim Kardashian 2028 Democratic presidential nomination
  - Kim Kardashian presidential run 2028
  - 2028 Democratic presidential nomination candidates Kim Kardashian
  - Democratic Party 2028 presidential primary candidates
  - Kim Kardashian politics presidential campaign

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Kim Kardashian 2028 Democratic presidential nomination | 10 | 15 | news:ok(15), reddit:failed(0) |
| Kim Kardashian presidential run 2028 | 10 | 15 | news:ok(15), reddit:failed(0) |
| 2028 Democratic presidential nomination candidates Kim Kardashian | 10 | 14 | news:ok(14), reddit:failed(0) |
| Democratic Party 2028 presidential primary candidates | 10 | 15 | news:ok(15), reddit:failed(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| news | 2028 Democratic Presidential Nominee Odds & Predictions - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxONVB6UnBBdFFvbV9OX0dhMER5VHNLa1B5ZHlxdnphY2hEWGtLclU5d1BJTGthVkJDVHBhcktNRWJMcHp2SXFFak1oR2U1UUN4N2Nua1I0X21pVVJ2YlpVcG82QnNmS3VpM1VQc3dnVmtlUmZpY3lHYjZuVG1yQm1hYktsMA?oc=5 |
| news | Republican Presidential Nominee 2028 Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxQdUx0eFBhRGhYdWNMbVBQWDlfUnhJbHB3Z0tSY2dmSHlEQU52dWFBRUlTU0dEcnZhMzRwRC1LRm1udUFMQXRfeHdfU19YMXJoN1hNU01SZVB0TzdXRXRYNUhQVlhkbDdXRUg4NVJsNGtCZ0FYb0ZuZ3lhbElPS25CcXJFa1JJd00?oc=5 |
| news | Sky News host Caleb Bond claims Kamala Harris would be a total disaster as the 2028 Democratic nominee. - facebook.com | https://news.google.com/rss/articles/CBMi3wFBVV95cUxPUnNqY2ZuZnI4aDUwY2Q5LTFxbk9UQmdNV3JqdUtNeVMwX1NXNWxzRDZQc29MYkRpTkRTUFltQncyOVMzaUVrZ0F1aHpBcGloeWhJQ09UeXlsT1RVUmhHNWhQWS1UNjliWUoyNGdmX216U3FDOU5vaGZ0b3JPTlFRS3Ywb2NoQ1M4OEFZZks3YUp3bUxwYnF2eWhNSG5yRjZHaVNmVDRyNE9xZEVHVVZSNGh3bXZvUUtlWFR0UUQyaEFKR0VvYUJ1Rzg1VWhzN01QY2kwMzVNeE41eVNnREU4?oc=5 |
| news | Gavin Newsom’s Chances of Beating JD Vance in 2028 Presidential Election - Newsweek | https://news.google.com/rss/articles/CBMigwFBVV95cUxPS25FQ1Q2REh0TVUzSjVpYUlNSTJkM1B6WmpacHplLXhGMG4ydUJmYXNKTDBmQkowV1Bncy1Da2xOZEF3YmlZQWszM3d0akp4cFRCNjVVaWJhV3ZPYUhXT05QbjJIWllkWjNqZy1qWVVESVJkU3BfVWtkemw0Uml5TlcyOA?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0010`
- Confidence: `0.5800`
- Edge: `-0.0055`
- Reasoning: There is no evidence in the provided items that Kim Kardashian is running, organizing, polling, or being treated as a plausible 2028 Democratic contender. The relevant 2028 Democratic nomination coverage appears focused on conventional political figures such as Gavin Newsom, Kamala Harris, and Alexandria Ocasio-Cortez. Kardashian is nationally famous and technically could run, but winning a major-party presidential nomination without prior electoral experience or campaign infrastructure is an extreme long shot. The market price of 0.65% looks high relative to the evidence, but because the event is far away and the edge is small in absolute terms, no_trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.001,
  "market_probability": 0.0065,
  "edge": -0.0055,
  "confidence": 0.58,
  "reasoning": "There is no evidence in the provided items that Kim Kardashian is running, organizing, polling, or being treated as a plausible 2028 Democratic contender. The relevant 2028 Democratic nomination coverage appears focused on conventional political figures such as Gavin Newsom, Kamala Harris, and Alexandria Ocasio-Cortez. Kardashian is nationally famous and technically could run, but winning a major-party presidential nomination without prior electoral experience or campaign infrastructure is an extreme long shot. The market price of 0.65% looks high relative to the evidence, but because the event is far away and the edge is small in absolute terms, no_trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "2028 Democratic Presidential Primary: Latest Polls - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMijwFBVV95cUxPSUg2TUVZbERhNXlwUVNleEdVNkg5Q1ZLeGlCdzFtREVyYk5LNTF1b3QyNmFkZ1hRVGttMWM0SGczeXFLRU5OMWFNZHU2eXNtdml4NzRza2Vtd1Q4YWw0aUlvOWdOdTJoalhyWmpPNm1ZOEhaRnVtaGlWclo2U3NleWxBVjJNY29ocHB5ZTJfWQ?oc=5",
      "summary": "Mainstream Democratic primary polling coverage tracks actual or plausible political contenders; there is no indication Kardashian is a serious contender."
    },
    {
      "source": "news",
      "title": "Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate",
      "url": "https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5",
      "summary": "Prediction-market coverage of the 2028 Democratic nomination centers on recognized political figures rather than Kardashian."
    },
    {
      "source": "news",
      "title": "Gavin Newsom’s Chances of Beat...
```

## 39. Will Phil Murphy win the 2028 Democratic presidential nomination?

- Top market ID: `559680`
- Condition ID: `0x29283b56d3eec6d1d89fff51793d9d2e01579d2379b1d3e9ebda175d3561e809`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `75221 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/39bfd551-4bf8-4950-b6a5-04c81b3b7d83.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559680`
- Selected condition: `0x29283b56d3eec6d1d89fff51793d9d2e01579d2379b1d3e9ebda175d3561e809`
- Selected question: Will Phil Murphy win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Phil Murphy, 2028 Democratic presidential nomination, 2028 Democratic primary, Democratic Party presidential nominee, New Jersey governor`
- Queries:
  - Phil Murphy 2028 Democratic presidential nomination
  - Phil Murphy 2028 presidential campaign
  - 2028 Democratic primary Phil Murphy
  - Phil Murphy Democratic nominee odds 2028
  - New Jersey Governor Phil Murphy 2028 president

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Phil Murphy 2028 Democratic presidential nomination | 10 | 16 | news:ok(15), reddit:ok(1) |
| Phil Murphy 2028 presidential campaign | 10 | 16 | news:ok(15), reddit:ok(1) |
| 2028 Democratic primary Phil Murphy | 10 | 20 | news:ok(17), reddit:ok(6) |
| Phil Murphy Democratic nominee odds 2028 | 10 | 16 | news:ok(15), reddit:ok(1) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Sky News Digital Presenter Gabriella Power weighs in on the top contenders to be the Democratic Party’s presidential can... | https://news.google.com/rss/articles/CBMi3wFBVV95cUxPUkRMMkJXQnhwMlAtcHYzRnhHRDRqNDU3M2EtNzJoRGRLTGdqalpQZTN1NUJJb21DcEVXaTAyNlU2cHdLQ3pmekNzeGFaSzdWU1dycFBzb0V3emdlSllNQTlPX0J5NmpwZElTdmlVa1drQ1VrZF9CeFpFU2VkT0Ntel80VGpkQUlnUXEyUkh0OTIzckNCdl9CUElUV2lWWm5DNHdpYXRMandGZzNpNUV5MG5KU0lrT3NnX2I4VmlnbnRxWjVkVFBmT0JfRHRUX0JoQ0xJMFZKX3U5aFRJLTZn?oc=5 |
| news | The 2028 Democratic Presidential Nominees Need to Start Now - Time Magazine | https://news.google.com/rss/articles/CBMieEFVX3lxTFBQWm9qa1hrdUR4Znd6T2ZONVhEQzhaRElYRDZuTldVdTlTYlYwUjV3UWw5WVhiWUhpQnBpUmNnNGVrQVdlMF95cWw3aVZmazZIN1QyNEJWcWk2T293U1V5dlRlTnNvYTF6WXgtb0UxU3c0X3plREFLRA?oc=5 |
| news | 2028 Democratic Presidential Nominee Odds & Predictions - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxONVB6UnBBdFFvbV9OX0dhMER5VHNLa1B5ZHlxdnphY2hEWGtLclU5d1BJTGthVkJDVHBhcktNRWJMcHp2SXFFak1oR2U1UUN4N2Nua1I0X21pVVJ2YlpVcG82QnNmS3VpM1VQc3dnVmtlUmZpY3lHYjZuVG1yQm1hYktsMA?oc=5 |
| reddit | CentennialElections' 2028 Democratic Candidate Tier List (As of May 2025) | https://www.reddit.com/r/thespinroom/comments/1kice8q/centennialelections_2028_democratic_candidate/ |
| news | Cory Booker, other potential presidential candidates are less coy about 2028 plans: ‘Of course I’m thinking about it’ - ... | https://news.google.com/rss/articles/CBMikwFBVV95cUxNTWt3Ui1pdFFuZmk3c2ZFYjJkcjZTWHpfMDRVamFFMUpXVlR3aW5CblNvZUVLWTRkNmRhVWtKajZUaVIyUzZWVTFxRUVCbnp4bWVISEZfdkVsMGVfUUg5clBLenoyOXRPSUIyMjN5c0pseEs0Z0o4WFh6NDU0WHhJMWhqZjhkT2pZRWFtNUJ2U3JpY2c?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0030`
- Confidence: `0.4600`
- Edge: `-0.0035`
- Reasoning: Phil Murphy appears to be a very long-shot 2028 Democratic nominee. The available evidence shows broad 2028 speculation centered on better-known figures such as Gavin Newsom, Kamala Harris, Cory Booker, Josh Shapiro, Gretchen Whitmer, Andy Beshear, and other governors/senators. The most directly relevant evidence is Murphy himself saying he would not put much money on a presidential run. He has experience as a Democratic governor of a blue state, but limited national polling traction, age concerns, and no clear signs of a serious campaign make his nomination probability below the already very low market price. However, because the absolute edge is tiny and the race is far away, no_trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.003,
  "market_probability": 0.0065,
  "edge": -0.0035,
  "confidence": 0.46,
  "reasoning": "Phil Murphy appears to be a very long-shot 2028 Democratic nominee. The available evidence shows broad 2028 speculation centered on better-known figures such as Gavin Newsom, Kamala Harris, Cory Booker, Josh Shapiro, Gretchen Whitmer, Andy Beshear, and other governors/senators. The most directly relevant evidence is Murphy himself saying he would not put much money on a presidential run. He has experience as a Democratic governor of a blue state, but limited national polling traction, age concerns, and no clear signs of a serious campaign make his nomination probability below the already very low market price. However, because the absolute edge is tiny and the race is far away, no_trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "NJ governor on run for president: ‘I wouldn’t put a lot of money on that’",
      "url": "https://news.google.com/rss/articles/CBMie0FVX3lxTE9hRklrLXVrV0Q1N2gwRXFfc01aQ0ZoazRBVTVzTlNPLXkxbEhOODJhTU5JTFNFX1YzQWhoZXlrQTU1Y05NVVhXUFBKR1dJWWlUdjlKS0tqMTVoT3c1T0kzUUtpdWlVeGxJM19NZlZEcUpxRGxYUmxONV9mb9IBgAFBVV95cUxOUVoxMXpxcFMxc0g1b1Ztd1pUeFJhb3d1TEJ1S041QTM3SHBBaFV3Vm9NNlJ4S2J2ekx0cnA5OW9WUVdWcEZSU3VOaGFZdlEtb3JnalZPdHJoT1FhVm9jZEQzV1BLcE05ZU1oalpxRDVLMWVPdG5FdXpvd3Vjd3BUUw?oc=5",
      "summary": "Murphy is at least being asked about a potential presidential run, indicating some speculative relevance to the 2028 field, though his answer was dismissive."
    },
    {
      "source": "news",
      "title": "Democratic Governors Are Angling for 2028",
      "url": "https://news.google.com/rss/articles/CBMirAFBVV95cUxOM2VhZ1lEbENQcDBySm5vRndGSHU3dkswemVCSWs1Tk1pZDhjOTlMOXNOMjFsX3ZJQmFaMDRfR2swRWRUVGU1UkpKMFcyb3hZR09RbGpFRElvSFRaOW9QR3Q5aTRSd05OZDFaY2pyRVVfUE1HWm5LQ094enZ1RFRMUUYtaExJd3JqREI0QXNudDJfSUMxemxxU00tUzVnSEs3aTVZMFFRVnhhTXNf?oc=5",
      "summary": "The 2028...
```

## 40. Strait of Hormuz traffic returns to normal by end of June?

- Top market ID: `1971905`
- Condition ID: `0x348cd9adf4f6855f58bd9c6dbf9ff251c4142ef77233a5dc95c65b4b61cd2187`
- YES/NO price: `0.0025` / `0.9975`
- Duration: `90206 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/f5c8c263-523b-430d-a5e9-32c15de06eea.json`

### Market Selection
- Selected ID: `1971905`
- Selected condition: `0x348cd9adf4f6855f58bd9c6dbf9ff251c4142ef77233a5dc95c65b4b61cd2187`
- Selected question: Strait of Hormuz traffic returns to normal by end of June?
- Matches top market: `true`

### Search Plan
- Keywords: `Strait of Hormuz, traffic, shipping traffic, returns to normal, end of June, maritime chokepoint, oil tanker traffic`
- Queries:
  - Strait of Hormuz traffic normal end of June
  - Strait of Hormuz shipping traffic June 2024
  - Strait of Hormuz tanker traffic disruption June
  - Strait of Hormuz vessel traffic AIS June
  - Strait of Hormuz maritime traffic returns to normal

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Strait of Hormuz traffic normal end of June | 10 | 16 | news:ok(15), reddit:ok(1) |
| Strait of Hormuz shipping traffic June 2024 | 10 | 17 | news:ok(15), reddit:ok(2) |
| Strait of Hormuz tanker traffic disruption June | 10 | 15 | news:ok(15), reddit:ok(0) |
| Strait of Hormuz vessel traffic AIS June | 10 | 16 | news:ok(15), reddit:ok(1) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Commercial ship traffic through Strait of Hormuz rises more than 50% over past week - Middle East Monitor | https://news.google.com/rss/articles/CBMixAFBVV95cUxNZ1FJc29tdFFaUGJKZkhMbEVNbGluRHFGQlJoRHZSUDIwQm40YUtjSVdaV2lqSTFFZ2ZtcUMwTWc5ODl1dGo3Mk9wTWh0RHhvS1AyNXN2bDVGYkU0ektkb1BpUWNBanZJTXpDaTlYdFlvQXZmMnRMN3VZdVktd0xFSmp2Q3ZzRjZWaUJ2WGpvdzlxbGl0aHFsWENoSEU0YjBjWVBZY0ppcnV2Q1V5TzdYR3NuNjdOSFI3ZVU4YVhtV1dsU0ph0gHKAUFVX3lxTE9MdlI2UkJSdTFWMEVRbXBJRHhNQkYyR09SbFFDcThWaHExeDZvbWlZMnVwN0gxYi1rT0ZyWkNtbVE3bUN5LXN1dkN2d1ViaWk1TTRWZzdtSmo4YUt1MWRIX1VvMDd3WFZyZFJrRUhkbldvNWxUS2tTNlNHZ0MwYXFoSnB6ZDltRVBCOGhWV2N2MzY2VzFERjJMMm1RVWNVY1Z3TVJya3RpckxvMmZTeG5ORUJxY2gwT2ZYa0Y1b3U2SXo1RG5FdENfaGc?oc=5 |
| news | Shipping Traffic in Strait of Hormuz Picks Up Again - The New York Times | https://news.google.com/rss/articles/CBMigwFBVV95cUxQQTd0QVRXbkw5eEstWW0taTJKbC1QMC1WTkhtVDMtdkJTUU4wZS13Yk1UWTNVTW0wZXM2Uzg0S1JsQXhlV1NOcWdQQzg3a0p5SWxnaUZxaW5RQkRnVWxiZ1dzZzVySEg1TktpQzMxb2czYnQzWkpYNzdvVW5fVXo2elJIWQ?oc=5 |
| news | Strait of Hormuz traffic sees sharp uptick but not back to normal - The Straits Times | https://news.google.com/rss/articles/CBMisgFBVV95cUxPM01UN09IUDRTek13MGV0YmN1aHFFeE9LbXpUZjRBdlF1X053ZW1pVmRfbkY4SU03dk9hUVUtTHVpOElVSXNiT244RGVVR2JZZUlOeWV6TjdJMU9PUlNYclprb01YbG5rZ1F0TnVvdFlQU1N0VjVCeW54SnZDMm16NkdLTDhfa1JIZUktVWh5ZlZIUHlOQU90R284TU9RM2JhSjdBbGNmcGMxRXA2WWtzSlln?oc=5 |
| news | Strait of Hormuz traffic rises post-US-Iran ceasefire agreement - Crypto Briefing | https://news.google.com/rss/articles/CBMilgFBVV95cUxPcGJIV01MUi03SUF1dWM4aDFjTUF0YmExdXpkYTF5NWhldVZ4MUd6bi04ZDNIMEZEclpYYjRpTEVYbG5tNGJ0MTVrZ0laeEY5Zm54NXlKMzhZZk5XelZsc1RqQWRvX3FoLV9ramNjdVFpTlJJcGVHbW9USWZ2RE12ZGJ4S3RCZDQ3UG9lY1hqeGhwT2tmeXc?oc=5 |
| news | Strait of Hormuz traffic to return to normal as soon as August, Kalshi traders speculate - CNBC | https://news.google.com/rss/articles/CBMiwgFBVV95cUxPM3FGVXB6QnY4aDYxeU9zMTE5UW1Ecy1CS1NqdFlzcGQ2aFQwS3Q3OGtpNWh0MnA2SHd5aXc2MWNWUm54ejQyZl9Mcklpczk3WTBVOXZ2RHNIVmVSWE8zbTdTSTZMNFN4c0gxSTRXTzItcDNCQ2NmS1d2U3hyU2RHT3FvcXZ4dmhMMGdtUFRGYUEzTkVpTzdFRXRTbEtyeHJZdVdsV2pVaFNrZ0llMlQ3clFYY3Y1N3BuNEFfd1VsUWdzZ9IBxwFBVV95cUxQNU96QURXX3lEdVNHLW5tcnVJMFo5M01id0t1bjNBanhoWi1mcDZvdUlHWmIwUEhaT1J1d1g2dE1QLTlydWE0MEY4V04teGI4RU1wM3RSZm15X1lYbHo5VVc3cGhLM25ob25YaVRLLWU4djduSEdlMl9FdW9qVWp4X3hKM0ZLUC1RRzdGdXJzanZJdGx2OXdFQ2FHLTdMQU96UGx2RkZBRnpPbFVHampHckh4eXBlX1F5SmhEX01OZEp1NTlfeXFR?oc=5 |

### LLM Decision
- Action: `BuyNo`
- Probability YES: `0.0010`
- Confidence: `0.6200`
- Edge: `0.0015`
- Reasoning: The end-of-June deadline has passed, and the evidence does not show a clear return to normal traffic. Several reports describe only gradual or partial recovery, renewed closures, vessel attacks, traffic stalls, and warnings that disruptions would last weeks. Positive reports indicate traffic picked up or recovered somewhat after ceasefire/framework developments, but they generally fall short of confirming normalization by June 30.

LLM raw output excerpt:

```json
{
  "action": "buy_no",
  "probability": 0.001,
  "market_probability": 0.0025,
  "edge": -0.0015,
  "confidence": 0.62,
  "reasoning": "The end-of-June deadline has passed, and the evidence does not show a clear return to normal traffic. Several reports describe only gradual or partial recovery, renewed closures, vessel attacks, traffic stalls, and warnings that disruptions would last weeks. Positive reports indicate traffic picked up or recovered somewhat after ceasefire/framework developments, but they generally fall short of confirming normalization by June 30.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Strait of Hormuz reopening gradually as 12 tankers transit after US-Iran framework deal - Anadolu Ajansı",
      "url": "https://news.google.com/rss/articles/CBMi1gFBVV95cUxNS09URkhLemdOUE1jNWNaejRvR01EQVVWZG9YaE5kb0kxd3NxdlR2eTVNcDE3dk9nUlc3aFlLNlZjMTZNTEJUN3VmV29vWVhKdUlyUnRtbmtaQjk3cVRXNnZ2NERtckR0Yy12TTZYR1pGQmExQk1yczlSYTBRTmtxUVRsR1htcE5CSThRMGxDcy1jUmc0T2RWS2lRMGRTTnNoV0ctVm5mOWN2MHozcmpnek9sMlRLTnhvbjE5YjJiNjNmcTlNQ2E1MDBFWEhmQzM0am5MMll3?oc=5",
      "summary": "Reports gradual reopening and 12 tanker transits after a US-Iran framework deal, suggesting some recovery but not necessarily normal traffic."
    },
    {
      "source": "news",
      "title": "Shipping Traffic in Strait of Hormuz Picks Up Again - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMigwFBVV95cUxQQTd0QVRXbkw5eEstWW0taTJKbC1QMC1WTkhtVDMtdkJTUU4wZS13Yk1UWTNVTW0wZXM2Uzg0S1JsQXhlV1NOcWdQQzg3a0p5SWxnaUZxaW5RQkRnVWxiZ1dzZzVySEg1TktpQzMxb2czYnQzWkpYNzdvVW5fVXo2elJIWQ?oc=5",
      "summary": "Indicates shipping traffic picked up again, supporting a partial rebound."
    },
    {
      "source": "news",
      "title": "CNN: Strait of Hormuz sees highest shipping traffic since April - Caliber.Az",
      "url": "https://news.google.com/rss/articles/CBMikwFBVV95cUxOeXZ5emg3WHR5WXVFVTI0M1oyZVdyN3dYcFM2c2I5bm4tWWhraXdHNVVnd0NLRWtkeGZBalRqN...
```

## 41. Will MrBeast win the 2028 Democratic presidential nomination?

- Top market ID: `559685`
- Condition ID: `0xc44edcfdedb422bae8ff1803e2178d1ee025fc41efd81400ccbede709e018841`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `49222 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/e3c38237-8913-4edd-808e-36f91d144f22.json`

### Market Selection
- Selected ID: `559685`
- Selected condition: `0xc44edcfdedb422bae8ff1803e2178d1ee025fc41efd81400ccbede709e018841`
- Selected question: Will MrBeast win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `MrBeast, Jimmy Donaldson, 2028 Democratic presidential nomination, 2028 Democratic primary, US presidential election 2028`
- Queries:
  - MrBeast 2028 Democratic presidential nomination prediction market
  - Jimmy Donaldson 2028 Democratic primary odds
  - MrBeast 2028 president Democratic nominee
  - 2028 Democratic presidential nomination odds MrBeast
  - Polymarket MrBeast 2028 Democratic nomination

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| MrBeast 2028 Democratic presidential nomination prediction market | 8 | 8 | news:ok(8), reddit:ok(0) |
| Jimmy Donaldson 2028 Democratic primary odds | 0 | 0 | news:ok(0), reddit:ok(0) |
| MrBeast 2028 president Democratic nominee | 10 | 11 | news:ok(10), reddit:ok(1) |
| 2028 Democratic presidential nomination odds MrBeast | 7 | 7 | news:ok(7), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| news | 2028 Democratic Presidential Nominee Odds & Predictions - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxONVB6UnBBdFFvbV9OX0dhMER5VHNLa1B5ZHlxdnphY2hEWGtLclU5d1BJTGthVkJDVHBhcktNRWJMcHp2SXFFak1oR2U1UUN4N2Nua1I0X21pVVJ2YlpVcG82QnNmS3VpM1VQc3dnVmtlUmZpY3lHYjZuVG1yQm1hYktsMA?oc=5 |
| news | Betting markets have a new favorite for the 2028 presidential election - The Independent | https://news.google.com/rss/articles/CBMiswFBVV95cUxPa1h5WnZVR3BvTUNXdTFuN3FCbjRUNW1jWDMtaFA2Uk9PNXNFY3JyMjFiUjFQUEpGak9fdXlnVU9mNVY5bmp2TlVmVE1Mam1lREVLSmFjdDhsRFVPUmZhcGo4MjUyTWp0Yy1FZVJBT3E4OEpLUW04MUJKS1hIc2VuWmJPcUhHYVloNnl3UklTTjdWRkdLTkhpWDBSMlVwOF9sOHFGb3VobTNTVkpBb0pMVHh5cw?oc=5 |
| news | 'Dumbest candidate will win': JD Vance mocks Harris–Newsom 2028 face-off — Here's what he said - The Times of India | https://news.google.com/rss/articles/CBMi-wFBVV95cUxNckl3ZnhHWG1PS3J0MHVxd3BnRWtsUlBtbTdYd18tTU0tMFZwTEhRWGthXzhYYkNfaFdGc2xTZkNxOV8zMXBaX3o1OTllUHpza3Z6a3JpSW5ibmVxLWRDa0F0TGlETW02YWdfbm1fYmV2UW04Z1F6N3R6MW12VFpnNEMwZnk3ZnVmWDBqc0pEbHNReW00OVAzYTlrY19rSmlvTUZQa3gzR0dLbmZGWWZzRUZkX2hvcFdrRzdGa3N5Sk5WdF90Z1ZlS01RNHFLaGtKRmhfdmpXWV9JZVVDTkVBMHdtX2wwYWlGWDhFX1ZWd3BReEVSNV9ueVlXb9IBgAJBVV95cUxNbk5UNkp6dEdyTFpUa1B2NzFVVm9vZ0lvaHFpaHBxdS1PTlAxWGl0NXZSR3BOaXd0N0Y1SXRxYkJIZFh4aFNBbFJHOWk2YUc2QmtMVEVER0ZMa2dJS2doNlFFcHdXVG1uRFhzR1VMeGxIRXQ2eWFWNVF1RzFDbE54c0M3ZU5nalNVaXZRdXdoU0FMX29VTnF6alpwMXRlbVNOUWtTakhxdk1acWxTak8ybGU5TnBXbWRTUmtyWVhDTmhIVFlFcUdBSXdDNVVpYVRKMXpZYkZrR3hnZ2ZkZmtIVWdQdlVlSXRLU20tZGJVM0U0czFwUnZwRzhKMzNLemli?oc=5 |
| news | Opinion \| The Casino That’s Eating the World - The New York Times | https://news.google.com/rss/articles/CBMigAFBVV95cUxPcVU5X2JyS05wYkF6RmxKZUxJOEo4d19FOFh2MVhmaGRZTkJBMk93ZWs3azhKSWo0eVdCckNrbGJRTTVuaDhNMzVTM1RaNHZGVHMzWTNnREpmcmlRM3FMWmN0bThqaC1lUDdGZEVvR1Zqd3hGQ2RIZkNUb2daSWlGRw?oc=5 |

### LLM Decision
- Action: `BuyNo`
- Probability YES: `0.0001`
- Confidence: `0.9200`
- Edge: `0.0074`
- Reasoning: MrBeast is effectively ineligible for the 2028 presidency because he will be about 30 years old in 2028 and about 31 at inauguration, below the constitutional minimum age of 35. The available evidence also points to any plausible MrBeast presidential ambitions being framed around 2036, not 2028. Mainstream 2028 Democratic nomination coverage focuses on conventional Democratic politicians such as Kamala Harris, Gavin Newsom, Andy Beshear, and others, not MrBeast. At a 0.75% market-implied probability, YES appears overpriced.

LLM raw output excerpt:

```json
{
  "action": "buy_no",
  "probability": 0.0001,
  "market_probability": 0.0075,
  "edge": -0.0074,
  "confidence": 0.92,
  "reasoning": "MrBeast is effectively ineligible for the 2028 presidency because he will be about 30 years old in 2028 and about 31 at inauguration, below the constitutional minimum age of 35. The available evidence also points to any plausible MrBeast presidential ambitions being framed around 2036, not 2028. Mainstream 2028 Democratic nomination coverage focuses on conventional Democratic politicians such as Kamala Harris, Gavin Newsom, Andy Beshear, and others, not MrBeast. At a 0.75% market-implied probability, YES appears overpriced.",
  "supporting_evidence": [],
  "opposing_evidence": [
    {
      "source": "news",
      "title": "MrBeast is prepping us for his presidential run in 2036 - Business Insider",
      "url": "https://news.google.com/rss/articles/CBMiiwFBVV95cUxPVXg3LUF6VlI0eFl2NVlsYlZLaFV6QmFkWG56aFlfWm5jMGtNX2NERVE5R3Y4Y182UUJvVjdtQm1aVnJqLWNNb3Y5UFdOMS1GbnRBY3RTYjRiemZBSVYyQnltMEpUZ1AwNXJmYWNEdkowUEpkUFJzZUFxVkNtTG1lSlNWclB0TWdmNnZZ?oc=5",
      "summary": "The relevant MrBeast-specific evidence frames a possible political run around 2036, when he would be old enough, rather than 2028."
    },
    {
      "source": "news",
      "title": "2028 Democratic Presidential Nominee Odds & Predictions - DeFi Rate",
      "url": "https://news.google.com/rss/articles/CBMigwFBVV95cUxONVB6UnBBdFFvbV9OX0dhMER5VHNLa1B5ZHlxdnphY2hEWGtLclU5d1BJTGthVkJDVHBhcktNRWJMcHp2SXFFak1oR2U1UUN4N2Nua1I0X21pVVJ2YlpVcG82QnNmS3VpM1VQc3dnVmtlUmZpY3lHYjZuVG1yQm1hYktsMA?oc=5",
      "summary": "Nomination-odds coverage centers on normal Democratic political figures rather than MrBeast, suggesting he is not a serious 2028 contender."
    },
    {
      "source": "news",
      "title": "Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate",
      "url": "https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1...
```

## 42. Will the U.S. invade Iran before 2027?

- Top market ID: `665374`
- Condition ID: `0x5db999fad322cea2914535aae5517060c3f80ad6d8c0231cde2124a434d16846`
- YES/NO price: `0.1350` / `0.8650`
- Duration: `124658 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/78cf7bd0-6505-40b4-a561-e02ab64ddc5f.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `665374`
- Selected condition: `0x5db999fad322cea2914535aae5517060c3f80ad6d8c0231cde2124a434d16846`
- Selected question: Will the U.S. invade Iran before 2027?
- Matches top market: `true`

### Search Plan
- Keywords: `U.S., Iran, invasion, military action, before 2027, U.S.-Iran conflict`
- Queries:
  - Will the U.S. invade Iran before 2027 prediction market
  - U.S. invasion of Iran before 2027 odds
  - U.S. Iran military action prediction market
  - Polymarket U.S. invade Iran before 2027
  - Metaculus U.S. Iran war before 2027

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Will the U.S. invade Iran before 2027 prediction market | 10 | 15 | news:ok(15), reddit:failed(0) |
| U.S. invasion of Iran before 2027 odds | 10 | 15 | news:ok(15), reddit:failed(0) |
| U.S. Iran military action prediction market | 10 | 16 | news:ok(16), reddit:failed(0) |
| Polymarket U.S. invade Iran before 2027 | 10 | 15 | news:ok(15), reddit:failed(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Polymarket highlights risks of US military action in Iran ahead of 2027 - Crypto Briefing | https://news.google.com/rss/articles/CBMic0FVX3lxTE1fdWFlZXpTNURpN0tBZnZVeHdZcEVsRW9vUjU3cmw3OW1pT2gweWVJR0p1QWlTODBsZFlaYUQ5M1M3d2JQYUVMWDVZdFVtVDFtYVByNlctLUlHeXdYMzM2d09IajZRMnZ3Q21CRGtZVklXRUk?oc=5 |
| news | An account with over $1.2 million in profits has purchased $34,000 worth of “The U.S. will not invade Iran before 2027” ... | https://news.google.com/rss/articles/CBMiXkFVX3lxTE05cU1FS3JIQjZLZVNJQlJsekZ0Z0ttck96WUMtbjBEQUFjMXh0YmVyR1EzdUJ3R1dibGxvN0VpMWtweklrMGt1ZEpSc04xMnJTQkprSEpNS2ZmSUxDbXfSAWNBVV95cUxNNWp2RkdBOGUxNTBKMUJLRlFmbXRYX1VzSEJuVjBJTmJBQ0NnWG5ncllVTzA5X3VZMG1mVS1PRW9vRE4zeEdCOWZDYzBPV3BZZ2RSbzk4TEFhRS11YmJGWEI5MDA?oc=5 |
| news | Bank of Japan’s dovish revamp raises doubts over rate-hike plans - Crypto Briefing | https://news.google.com/rss/articles/CBMib0FVX3lxTE1aYVNGMXFOUHltSGdJQk1MSWpLMzZBRE5wMWNGY2J6ajhNS0JFakFxYVBtR2w1dDFCSlFiZ3JJSVRHUUV3YTNoUnhJZGNtZWFXUFNrOF96TTlSZ29FSXBtNEhmRkVVajhYQXpoT3E0MA?oc=5 |
| news | The Iran war could drag into 2027, analyst warns. The economic fallout is just getting started - Fortune | https://news.google.com/rss/articles/CBMingFBVV95cUxQUWZYR0xpQTVlTXJVM2ItWV9lSDBTSEpzUkNfMG9pR1B2bnl2N2V2U3Q3MDdLODlHcGV4Y0NhZzlRejg5dTVNci00VFlUSFNpbkFEZURfb25tYnNlYUd4ODk5YWprcjFRdmhmYXRxZDhxVTJFX0F6TmdRa016ckdtaGtXU1dvR0hlTjBLamVqV09xQkNNeC1TdXl0TEpyUQ?oc=5 |
| news | Fresh accounts netted $1 million on Polymarket hours before US airstrikes on Iran: Bubblemaps - The Block | https://news.google.com/rss/articles/CBMixgFBVV95cUxQX0pmN2JWaVNDQk5mM3E4cUZsMUhyV1J4WkdPQ3paVEJjc2lSYVFVbGZYQnZLYTAteW9XOXBaODU2SXFXVnpKT0FicmNlbVRlUjBkYWtrckxxMzloRy1Qb09SR1lLZHRkV1A0NDIzdnVnTnZDRGRLLVgtS2RLTGIyZ056LUxtUkhxcUgtSE1WVDB1ZjdQeXgzTWRmWFhVRDdmQUNReHhDVzB2TnhvdDliUzhuX3lBTnhGRkRRc09vVFBxZ1hDQlE?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.1000`
- Confidence: `0.3500`
- Edge: `-0.0350`
- Reasoning: The evidence indicates elevated U.S.-Iran military tension and prior or possible U.S. strikes, but most items are about prediction-market activity rather than direct military indicators such as troop deployments, congressional authorization, evacuation orders, or sustained operational preparations for an invasion. A U.S. air or missile strike is not necessarily an invasion, and the market question likely requires a higher threshold than limited military action. Given the short time remaining before 2027, a full U.S. invasion of Iran still appears unlikely, though not impossible. My estimate is below the market price, but the edge is modest and the evidence quality is weak, so no_trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.1,
  "market_probability": 0.135,
  "edge": -0.035,
  "confidence": 0.35,
  "reasoning": "The evidence indicates elevated U.S.-Iran military tension and prior or possible U.S. strikes, but most items are about prediction-market activity rather than direct military indicators such as troop deployments, congressional authorization, evacuation orders, or sustained operational preparations for an invasion. A U.S. air or missile strike is not necessarily an invasion, and the market question likely requires a higher threshold than limited military action. Given the short time remaining before 2027, a full U.S. invasion of Iran still appears unlikely, though not impossible. My estimate is below the market price, but the edge is modest and the evidence quality is weak, so no_trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Polymarket odds of US invading Iran this year reach 63% after Trump's post",
      "url": "https://news.google.com/rss/articles/CBMi0wFBVV95cUxNNl9ORHlQS21Td3VrOG53dW9FQXFTUXNwbGt3WjhLLXlHSTFvLW9tYmx1S05sUU9tSVZaUFg1ZDJYc3NxVzVzYUhwUVFLMEV2UTZqamZmU1ozZHI2UVQ1S3oyMHpoZWlLM3lvbDctMUtRRW5sM2hEVW5DZUZONHU5aXZxZFFqZWRTUXBIWm9yRm1SV1hRcHR0cUVSdURkZ1NCNTAyZmRZZTRYNzc3VGhYb0xNZS1rYzdoSGdMbHM5RVVqcHJnM093cnRIdWlxYkFwajFZ?oc=5",
      "summary": "Reports a sharp temporary increase in prediction-market odds after a Trump post, indicating traders saw heightened risk of U.S. military action against Iran."
    },
    {
      "source": "news",
      "title": "Trump claims US strikes thwarted Iran’s nuclear ambitions",
      "url": "https://news.google.com/rss/articles/CBMijAFBVV95cUxOUVpKMzZqQnlIYjRzbm1jZGlhSnZYUWl0M29tVVFVWW9sZVBaX2hYZkdFQmUySWx0VVBvUGVoOHNRTEhVVEQtSjVsUi1UdDVIUUVIdWlqV0wzMUd1Tk1lQTUyQVpaZXFDSUxpVjQyajRPaWxQdjJDVmFGVThXQjd6ZDBEYlZBSlJHVmRLWA?oc=5",
      "summary": "Suggests the U.S. has used direct military force related to Iran’s nuclear program, raising escal...
```

## 43. Will Zohran Mamdani win the 2028 Democratic presidential nomination?

- Top market ID: `559671`
- Condition ID: `0x3535fb2f4aef6619dde8b367cb5e5d209526bb496d5d9778428c58a0252435e3`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `64984 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/1627d928-397b-4334-9ad7-61cebcc656d8.json`

### Market Selection
- Selected ID: `559671`
- Selected condition: `0x3535fb2f4aef6619dde8b367cb5e5d209526bb496d5d9778428c58a0252435e3`
- Selected question: Will Zohran Mamdani win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Zohran Mamdani, 2028 Democratic presidential nomination, Democratic Party presidential primary 2028, 2028 U.S. presidential election, Mamdani 2028`
- Queries:
  - Zohran Mamdani 2028 Democratic presidential nomination
  - Zohran Mamdani presidential primary 2028
  - 2028 Democratic presidential nomination candidates Zohran Mamdani
  - Democratic Party 2028 presidential primary candidates
  - Zohran Mamdani 2028 election odds

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Zohran Mamdani 2028 Democratic presidential nomination | 10 | 15 | news:ok(15), reddit:failed(0) |
| Zohran Mamdani presidential primary 2028 | 10 | 15 | news:ok(15), reddit:failed(0) |
| 2028 Democratic presidential nomination candidates Zohran Mamdani | 10 | 15 | news:ok(15), reddit:failed(0) |
| Democratic Party 2028 presidential primary candidates | 10 | 15 | news:ok(15), reddit:failed(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Mamdani confirms Harris phone call, says she’s been ‘in touch’ as speculation swirls over 2028 White House run - Washing... | https://news.google.com/rss/articles/CBMiogFBVV95cUxPXzJUZDNLc0JuclFCa21lTlJXbHZBY1BISVVGVXR2bUVjSEQtTWZGVmNWZ0JTRl83YUhpc2pqMFllYVRNazRTLXEwdGt3cFR3ZUpBaS1ubHdMb1dGbHZ0NnFYVFl1WXh4MGUxX3BzeDluUF91WmNqT3kwYXB0MVF0b3c0RHM2a1Fjb21pTVFIMmpvRnk3aVFIcW8yUTlkLWxhaEE?oc=5 |
| news | Mamdani Confirms Talks With Former VP Kamala Harris Amid Reports 2028 Contender Strengthening Ties With Anti-Israel Acti... | https://news.google.com/rss/articles/CBMi9wFBVV95cUxQQWt4dktNaXJyZXRjcjhKQWViV1RnVXdOa0ZsdEU4aW5UdC1TakExaC1ybmNBeVcxSThWdEpLLVUzcXNXTDd6MmJmQnQxTmpuRU91ZlA2dHlHWXJjVXU2UzFPSkpFcUg3QlIyV3llMGhKeWNfUVpnUU1pQjNHeTVzRVNQMkN3NmppWWF2UGkzVXUxaXc3dFM5UVc0NlM5LUtsRkNXckZqaGZRa3RHVmZ2UEdIWWNmSTk0M0lmRjB0TWlUZHJfNXRQUGhaZnZqNXNIbmt5Z2tRWTBWQjh6TUJUQnlFZi1kQ0NjUm01MzNGOGlhOHBtbnRR?oc=5 |
| news | Re-branding? Dem 2028 frontrunner calls Mamdani in bid to appeal to younger voters - SILive.com | https://news.google.com/rss/articles/CBMixAFBVV95cUxOcGkydFFMdUVHQ3FJemw3cUZGQ1dCeGpja3FtVXR0akVtRThNNENzTTYwU0lna2RUWVF6aEU1eEV5UnRSTEZHZ3JLZmgxMFBOV2F2OHhJMjU4VHBKZkVnTE02cDd5Q1VrMHlKUFBfeDE0bU5MT3ZkS3VnQTVsb0MtdTZTVGFXWW16MnN6eTFEcGVORXBCcXJudkF1X0NEck9LWlVEdGxhR2p1S3dDdVJMOF94SldSb29idlhqWkFXNURQT21R0gHYAUFVX3lxTFAyWGoxUzh4V1E1aEJrTTREcUJ0T2xyeGhxVEtQdjFtQTlFUC1zeFdRTFNKT0tEWGRuVTFEaWZsaFRPblJZRFZyRl8xN3E0bWJQdHhCVnNlc09oMFVTMm9KYlFQZFhzanhuUHRtc2RtY2Z3UGZ5TFpncHJEaDY1UDVYcTRMUk1zUk9jTGN3Zk1ubWlXVTFleHMzQUZoV2xuYnd2ZWZoZmxpMGtXSGdtMnh0TXpCOW1hZ21pUmlqSThTQ3BuRWVYSUZDbTJDc2tXM0JoRXdEc0hqVg?oc=5 |
| news | Kamala Harris reaches out to Mamdani, anti-Israel progressives as polls show her leading 2028 Dem primary - New York Pos... | https://news.google.com/rss/articles/CBMi2AFBVV95cUxOWXN4dmp0SHB0TElRdWwxSDdnRVN2Q3BHMzdPdHh3TEU2RktqNWlIMjZfNmtNdDMySS1Nb0txLUpmRTNuT0VMZ1Y3T29ZWDZycDZWN214ZXIyWENBUTUzTlhZek5tUHpkYTdlZzdiQlFNMkE5eFA3U21kY2lOMGNweU0tUFg5bWJvLXM4SXJCZlQyYTY0NGVPVUFoeHkwZFV6YnNua1lfVUJXUWR1QUgzM3E1UUZ2RmNNUmEyb3FVanF3aWRuQmxremVqNGJwaVFES3JLdV9rWmQ?oc=5 |
| news | Kamala Harris forms power pact with NYC Mayor Zohran Mamdani — as their lengthy phone call emerges - New York Post | https://news.google.com/rss/articles/CBMioAFBVV95cUxPWFk5WUFhejhBUXh5bFhYQU9QeUlOdUxvek43Uk1Ub0h3aGRoeUJiSUJuNjZZdkxwZkR5ZEd0R1NzTktCZnphOV9qanVrMWw1VzJIWm1DZEtHTGNLenZEVUNnOWs1VWY2UzI4RW1FT0Z6MFNNY2tLZVdVUTJCTElLbmhucVdaRnBfeXVRc1I3V0ZrQzdYUkNRVGdXbGVucS1r?oc=5 |

### LLM Decision
- Action: `BuyNo`
- Probability YES: `0.0005`
- Confidence: `0.8600`
- Edge: `0.0070`
- Reasoning: The market price implies a 0.75% chance, but Mamdani appears to face an overriding eligibility barrier: he was born outside the United States and is not a natural-born U.S. citizen, making him constitutionally ineligible for the presidency. Even setting that aside, the evidence mostly shows him as an influential progressive/DSA figure and factional power broker, not as a viable 2028 Democratic nominee. Current discussion centers on Harris, Newsom, AOC, and broader left-wing influence rather than Mamdani himself winning the nomination. His socialist/pro-Palestinian branding would also be a major obstacle in a national Democratic primary.

LLM raw output excerpt:

```json
{
  "action": "buy_no",
  "probability": 0.0005,
  "market_probability": 0.0075,
  "edge": -0.007,
  "confidence": 0.86,
  "reasoning": "The market price implies a 0.75% chance, but Mamdani appears to face an overriding eligibility barrier: he was born outside the United States and is not a natural-born U.S. citizen, making him constitutionally ineligible for the presidency. Even setting that aside, the evidence mostly shows him as an influential progressive/DSA figure and factional power broker, not as a viable 2028 Democratic nominee. Current discussion centers on Harris, Newsom, AOC, and broader left-wing influence rather than Mamdani himself winning the nomination. His socialist/pro-Palestinian branding would also be a major obstacle in a national Democratic primary.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Analysis | Mamdani views 2026 House endorsements as a 2028 test - The Washington Post",
      "url": "https://news.google.com/rss/articles/CBMioAFBVV95cUxOTUxKcUZtUW16MFBTT0ZkRkQ0RmtMRUh3WDVYLVYtUkV0ekdQT0ZsR29WOVoyeGxGSmctOHRreEViSEJKQmk0MlhlTmNtY1VrVWpnX2NfZUZrWUQyTGdMWmJRTTVwZFZZZW9IUkJURXR2Z0Zma3lvTmIzaDBLM2pXaXB2QUU3RHRmZnJrdnRJZl8zZU5DbGVXR0NRVTUxZ2Y3?oc=5",
      "summary": "Suggests Mamdani is building influence through endorsements and may see 2026 as a test of his movement’s strength ahead of 2028."
    },
    {
      "source": "news",
      "title": "Democratic socialists are coming for 2028 - Politico",
      "url": "https://news.google.com/rss/articles/CBMinwFBVV95cUxOY0hRd0pTUS1VNE95ZXJ6OUpEVlByaUNUU05oNWxOdzA4V19xSXJUZGNPenlDRF9yQ2VlTnVQS2RyUk9RNTY4ajFETElsTnp1cFdGMmFyV19saS13eWMyRWJvX1NKcEFRdWpkTGhXcWJzVnNRZmJjZEVYRmlkM05GSFNuUDZoR1N2SWw4QjVVSzNWcGRWUXFPSUhZOVdIdEE?oc=5",
      "summary": "Reports growing ambition among democratic socialists to influence the 2028 Democratic presidential primary."
    },
    {
      "source": "news",
      "title": "Clean sweep as 3 candidates endorsed by Mamdani win primaries ...
```

## 44. Will Liz Cheney win the 2028 Democratic presidential nomination?

- Top market ID: `559678`
- Condition ID: `0x46dbd48d6bde5b81edb480e0f676a2cdda6c6b592c4d86a9367c7ad5a9870195`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `56004 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/dac7a6ef-7b03-462e-90fe-61b067346e5f.json`

### Market Selection
- Selected ID: `559678`
- Selected condition: `0x46dbd48d6bde5b81edb480e0f676a2cdda6c6b592c4d86a9367c7ad5a9870195`
- Selected question: Will Liz Cheney win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Liz Cheney, 2028 Democratic presidential nomination, 2028 Democratic primary, Democratic presidential nominee 2028, Liz Cheney 2028`
- Queries:
  - Liz Cheney 2028 Democratic presidential nomination
  - Will Liz Cheney run for president in 2028 as a Democrat
  - 2028 Democratic presidential primary candidates Liz Cheney
  - Liz Cheney Democratic nominee 2028 odds
  - 2028 Democratic presidential nomination prediction market Liz Cheney

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Liz Cheney 2028 Democratic presidential nomination | 10 | 18 | news:ok(19), reddit:failed(0) |
| Will Liz Cheney run for president in 2028 as a Democrat | 10 | 15 | news:ok(15), reddit:failed(0) |
| 2028 Democratic presidential primary candidates Liz Cheney | 10 | 15 | news:ok(15), reddit:failed(0) |
| Liz Cheney Democratic nominee 2028 odds | 10 | 15 | news:ok(15), reddit:failed(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | How socialists took over the Democratic Party | https://www.washingtonexaminer.com/news/campaigns/congressional/4626998/how-socialists-took-over-democratic-party/ |
| news | Sky News Digital Presenter Gabriella Power weighs in on the top contenders to be the Democratic Party’s presidential can... | https://news.google.com/rss/articles/CBMi3wFBVV95cUxPUkRMMkJXQnhwMlAtcHYzRnhHRDRqNDU3M2EtNzJoRGRLTGdqalpQZTN1NUJJb21DcEVXaTAyNlU2cHdLQ3pmekNzeGFaSzdWU1dycFBzb0V3emdlSllNQTlPX0J5NmpwZElTdmlVa1drQ1VrZF9CeFpFU2VkT0Ntel80VGpkQUlnUXEyUkh0OTIzckNCdl9CUElUV2lWWm5DNHdpYXRMandGZzNpNUV5MG5KU0lrT3NnX2I4VmlnbnRxWjVkVFBmT0JfRHRUX0JoQ0xJMFZKX3U5aFRJLTZn?oc=5 |
| news | 2028 Democratic Presidential Nominee Odds & Predictions - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxONVB6UnBBdFFvbV9OX0dhMER5VHNLa1B5ZHlxdnphY2hEWGtLclU5d1BJTGthVkJDVHBhcktNRWJMcHp2SXFFak1oR2U1UUN4N2Nua1I0X21pVVJ2YlpVcG82QnNmS3VpM1VQc3dnVmtlUmZpY3lHYjZuVG1yQm1hYktsMA?oc=5 |
| news | Sky News host Danica De Giorgio details how US former vice president Kamala Harris is losing support amid her 2028 presi... | https://news.google.com/rss/articles/CBMi3wFBVV95cUxOYW1wOE1MNms0bHFjRG9HVDJhLUI0Q0piRVNhY0I0amhXNnpLLXc5dnFtdWNNZ2ktdEpBd1R4Mk95UVM1ZUVrRUNJcnZrZWdxMy1ySzRoYVNlLUczRHBDak84RGFvbVZqRVBZREJQRWtrYWdtUlRVZ3ZOenZFbHpZaXh4QzVCZEdBcjRPenVtR2RvcW1ULS10dEtQUTJ0dllSdFJ2a00xU1FkeFBveTFsZUJQX203ZTZCV0JqN3YzWnR2RERNRnA4QjBfdWZVcElvUXNMWDRuVVNCcDRIdnBN?oc=5 |
| news | The road to the 2028 GOP nomination: Vance will be extremely difficult to beat, but someone will try - Washington Examin... | https://news.google.com/rss/articles/CBMimwFBVV95cUxNYkZfOGZTcTd4T0VtSHdyMndwbkZ2THR1MFFkQm9Wb1dHaVZpV1pERzAwRjRQdHA2Szg2S05CbkltWm1KelRaZmlua3FULVFISzhYUFlQRUdzc0stNzdQQ0o1bGVRdXBydU9SZVhMNkpkdm5lZE1WcnFpMlB0VGZ4OUFpOGtVRUd1d2JOTjM3RXdzMF9ibDhFV3VBdw?oc=5 |

### LLM Decision
- Action: `BuyNo`
- Probability YES: `0.0020`
- Confidence: `0.6700`
- Edge: `0.0055`
- Reasoning: Liz Cheney winning the 2028 Democratic presidential nomination remains extremely unlikely. She is a former Republican with conservative policy positions, and current early 2028 Democratic discussion centers on figures such as Kamala Harris, Gavin Newsom, Pete Buttigieg, and potential left-wing candidates. The provided evidence contains only one Cheney-specific article, and it appears speculative rather than indicating an actual Democratic campaign or meaningful party support. The market price of 0.75% is already very low, but still seems above a reasonable estimate.

LLM raw output excerpt:

```json
{
  "action": "buy_no",
  "probability": 0.002,
  "market_probability": 0.0075,
  "edge": -0.0055,
  "confidence": 0.67,
  "reasoning": "Liz Cheney winning the 2028 Democratic presidential nomination remains extremely unlikely. She is a former Republican with conservative policy positions, and current early 2028 Democratic discussion centers on figures such as Kamala Harris, Gavin Newsom, Pete Buttigieg, and potential left-wing candidates. The provided evidence contains only one Cheney-specific article, and it appears speculative rather than indicating an actual Democratic campaign or meaningful party support. The market price of 0.75% is already very low, but still seems above a reasonable estimate.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Liz Cheney has lost the battle — but she might win the war in 2028",
      "url": "https://news.google.com/rss/articles/CBMiqwFBVV95cUxNRGJCVHlNc0ZlLVF3VG9OMFhwaWVpNjUwcTdHOXJyc3ZIUC1vQlcyeW1nT2dsNjBYZms5Wks4bjZFcWZkdDIwQkFqeW5YOWxaQjFEclpVRjJadXV4ZHQ5MWpUSkNOOFNnSEgtcjNYci1kZUVHVnFXY21kZV9jWE1FRHNpaUlSdWRiQVlDYkx0WjZrcWhLY2UzdHlCX3pveE45V09UWUtpMFJVQ3c?oc=5",
      "summary": "The only Cheney-specific item suggests some speculative relevance for Cheney in 2028, but does not establish that she is running as a Democrat or has nomination-level support."
    }
  ],
  "opposing_evidence": [
    {
      "source": "news",
      "title": "Buttigieg, Newsom and Vance top way-too-early 2028 New Hampshire poll",
      "url": "https://news.google.com/rss/articles/CBMifkFVX3lxTE5hQnFSUktFcUJueEdUVElmVVMxelVrVlhYZ0hrUlV4Vm9CZHFKTWlKcHcya1ZvTk4tUkZuNXZTZXBwdHAwM1A3VDRod0NxNmwtLVhQX0FrVEU1ZzFQajZhdGYyOG9hRTc1UU1vYk9GS2cxa1ZNb1JnUUZfYnh2UQ?oc=5",
      "summary": "Early polling highlights mainstream Democratic figures such as Buttigieg and Newsom, not Cheney."
    },
    {
      "source": "news",
      "title": "‘Like Two Cats Circling’: Kamala Harris and Gavin Newsom Weigh a 2028 Showdown",
      "url": "https:...
```

## 45. Will China invade Taiwan by end of 2026?

- Top market ID: `567621`
- Condition ID: `0xd9fb1184af0064e5e34b129f5b79afa5a17b7e32f2953ab05efed82315fee6d4`
- YES/NO price: `0.0365` / `0.9635`
- Duration: `57226 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/e3fb386d-77ce-465b-b355-70c1e99a8236.json`

### Market Selection
- Selected ID: `567621`
- Selected condition: `0xd9fb1184af0064e5e34b129f5b79afa5a17b7e32f2953ab05efed82315fee6d4`
- Selected question: Will China invade Taiwan by end of 2026?
- Matches top market: `true`

### Search Plan
- Keywords: `China, Taiwan, invasion, cross-strait conflict, military action, end of 2026, 2026`
- Queries:
  - China invade Taiwan by end of 2026 prediction market
  - Will China invade Taiwan before 2027 market
  - Taiwan invasion 2026 Metaculus
  - China Taiwan war by 2026 Polymarket
  - cross-strait conflict 2026 prediction market

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| China invade Taiwan by end of 2026 prediction market | 10 | 15 | news:ok(15), reddit:failed(0) |
| Will China invade Taiwan before 2027 market | 10 | 15 | news:ok(15), reddit:failed(0) |
| Taiwan invasion 2026 Metaculus | 0 | 0 | news:failed(0), reddit:failed(0) |
| China Taiwan war by 2026 Polymarket | 10 | 15 | news:ok(15), reddit:failed(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | China urges US to maintain constructive strategic stability relationship - Crypto Briefing | https://news.google.com/rss/articles/CBMiogFBVV95cUxNVWtNSDhmQ2RqNl9MYlo2c3B1OWJXWmhmNVlVWE9ydk10aVMtcG1kdjNsdWRzWWs0QjFUSXdCQlBCZlpKN01DdzcwN0d6ZVd3V0NxeXVWZlQ4MWVYeFJ5TFhaZ0g0NkJvRFV1OVZGM2ZEVHI5YVFyd2loRE54dzd1dExhVzg2Y0E5MzlkbDJYdU1YX3VYYWg0VC1vMi1aZUNzdGc?oc=5 |
| news | China’s 2026 invasion of Taiwan drives millions in betting site volume - Plataforma Media | https://news.google.com/rss/articles/CBMiogFBVV95cUxPRHB3R0FzYktucl90ck9iMl9lRHRaYl8yUEFrV3psaWVQR3YtLXNUSWk0ZTRRbjRLaF8wRlAzUWdaaEhMU0FwQzRUQzNwcF85R1Nic1VLQVhZaXNoUHh5ODhDRm5hRGgtblpOdXluNThUd2QycjlSTUhDSEpobGVvZjZ1ZU44c1c1a2d4THg2V09UWXVoQXFaRzdCVVdSSUszOUE?oc=5 |
| news | Could China invade Taiwan in 2026 ? - Eurasia Business News | https://news.google.com/rss/articles/CBMigwFBVV95cUxQczRYN2RnMXctRUhzNWxqY3JZbzUyVVFjMHhZcHdZbGd3UW1yal9wRzdGTENXMnBOekVtRzY1TEE4SXhPcENFeDlZdnRPMi03TEI4MzNZdGJ1QkhHczhqSlp5WlBveEhraXVqMFAwdTNMVDd0WXJmbGNyb3RZd3ZGNGdINA?oc=5 |
| news | Prediction Markets Could Be a Valuable OSINT Tool \| Proceedings - June 2026 Vol. 152/6/1,480 - U.S. Naval Institute | https://news.google.com/rss/articles/CBMiVEFVX3lxTE9rYmZqMF9mU010LTRkaVJYUWN1RkYwaWxnLVR3dzRpS2ZnN3ItUFdQZVo0a2VzSjVJMUI4Qm84VnNpMEJKaUhRUmczeDliMzY2RXNRSg?oc=5 |
| news | Tim Cook 'Sleeps With One Eye Open' After CIA Taiwan Warning, But Do Prediction Markets Agree He Should Be Worried? - Ya... | https://news.google.com/rss/articles/CBMieEFVX3lxTE04elhURWtWWGxmOGI4dEk5ZVFwMDd5YlFOV096elZXV0NtLTZQc2dzQTNLNG9STkZQaFNyQ2o1MGhSd21jcFNCZVhjazYySUFWR0tSWWRtOFRhdnBiY3J0TG5BS0JjbEMzVDdrYmVHaXdpZGEwZkFfZw?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0200`
- Confidence: `0.6200`
- Edge: `-0.0165`
- Reasoning: The market asks about an invasion by end-2026, leaving roughly six months. The strongest cited evidence points to concern about a possible 2027 window, not an imminent 2026 invasion. Multiple reports say U.S. intelligence does not assess that China currently has a plan to invade Taiwan by 2027, which weighs against a 2026 event. Cross-strait tensions and Chinese military pressure remain real, but a full invasion is a high-cost, highly visible operation likely requiring major mobilization indicators. The market price of 3.65% is plausible as a tail-risk premium, but my estimate is lower at about 2%. Given uncertainty about contract resolution and limited direct evidence of near-term intent, the edge is not strong enough to trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.02,
  "market_probability": 0.0365,
  "edge": -0.0165,
  "confidence": 0.62,
  "reasoning": "The market asks about an invasion by end-2026, leaving roughly six months. The strongest cited evidence points to concern about a possible 2027 window, not an imminent 2026 invasion. Multiple reports say U.S. intelligence does not assess that China currently has a plan to invade Taiwan by 2027, which weighs against a 2026 event. Cross-strait tensions and Chinese military pressure remain real, but a full invasion is a high-cost, highly visible operation likely requiring major mobilization indicators. The market price of 3.65% is plausible as a tail-risk premium, but my estimate is lower at about 2%. Given uncertainty about contract resolution and limited direct evidence of near-term intent, the edge is not strong enough to trade.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "U.S. Intelligence Reportedly Informed Tech Leaders China May Invade Taiwan in 2027, Stirring Chip Disruption Concern",
      "url": "https://news.google.com/rss/articles/CBMi1gFBVV95cUxPQ01reTg4MTF2aXVJYnM3U0lXaVBpYXdzUF8yQ2pqdTd6Yi1qSlY4a1JhTFF2MTBHdElKckZPTjY2cjJseUo5eGhsODdkWEw4R0drNEROaDdNWXo3NG5pbXZGUXFqbHdnNWFIOXBvaEFIZTRQby1ka19kSFRrOXc2SjRtaVNrcWpyOVF4c0ZYdm4wYUtWeVppbXpDODUzR1ozS0JlZGE5WUNuNURxc0JDa1JWaUNNVTRINTJFSU45N2FkU2g1TGhaVXl2VmluOE1xaTc3NUFn?oc=5",
      "summary": "Reported U.S. intelligence warnings to technology leaders suggest concern over a potential Taiwan contingency, but the cited timeframe is 2027 rather than 2026."
    },
    {
      "source": "news",
      "title": "US gov't warned Nvidia CEO Jensen Huang, Tim Cook, and Lisa Su that China could invade Taiwan by 2027",
      "url": "https://news.google.com/rss/articles/CBMitAJBVV95cUxPb09kclo1cXhuYkl1TGpmUVhPakxKQnUxbTZQekxBRnIyakh0OURoZUtYQnRUSi1uNkZxRWsySjJadk5ZZzhqV0F0aW5tajZTOFJuTTJOLTNhODB3RmFWWlBqaXBHNkRpa0lTSGVtWGZkS1poRzRObk5rSWdJUUJJQVI5ajNhSEczak...
```

## 46. Will Kim Kardashian win the 2028 US Presidential Election?

- Top market ID: `561254`
- Condition ID: `0x7f695758278e6d4d9e63df862afa88d664d3402a3d26e4d32ae05121cdbddba6`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `54540 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/89c02117-93df-483a-83f8-c9f1fe9bc449.json`

### Market Selection
- Selected ID: `561254`
- Selected condition: `0x7f695758278e6d4d9e63df862afa88d664d3402a3d26e4d32ae05121cdbddba6`
- Selected question: Will Kim Kardashian win the 2028 US Presidential Election?
- Matches top market: `true`

### Search Plan
- Keywords: `Kim Kardashian, 2028 US Presidential Election, US president 2028, 2028 presidential candidates, celebrity presidential run`
- Queries:
  - Kim Kardashian 2028 presidential election
  - Kim Kardashian running for president 2028
  - 2028 US presidential election candidates Kim Kardashian
  - Kim Kardashian political ambitions president
  - prediction market Kim Kardashian 2028 president

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Kim Kardashian 2028 presidential election | 10 | 15 | news:ok(15), reddit:failed(0) |
| Kim Kardashian running for president 2028 | 10 | 15 | news:ok(15), reddit:failed(0) |
| 2028 US presidential election candidates Kim Kardashian | 10 | 15 | news:ok(15), reddit:failed(0) |
| Kim Kardashian political ambitions president | 10 | 15 | news:ok(15), reddit:failed(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Presidential Election Winner 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMigwFBVV95cUxPZkxlbXBTTHNoQTNEOE9EVTJGTUtMbTEybmxKUldCLTlLQkg1SmFGZndjQXVGUFRGUzV0SzNydDdmSXBQS09XYXYxUjVSY0JxclBkYkVpTGlLS1N4UEloRlZ4QU1Pd2NLRlFSazl5SlE3MGlZVms3X1hyYUkzalNCX3pLQQ?oc=5 |
| news | Gavin Newsom’s Chances of Beating JD Vance in 2028 Presidential Election - Newsweek | https://news.google.com/rss/articles/CBMigwFBVV95cUxPS25FQ1Q2REh0TVUzSjVpYUlNSTJkM1B6WmpacHplLXhGMG4ydUJmYXNKTDBmQkowV1Bncy1Da2xOZEF3YmlZQWszM3d0akp4cFRCNjVVaWJhV3ZPYUhXT05QbjJIWllkWjNqZy1qWVVESVJkU3BfVWtkemw0Uml5TlcyOA?oc=5 |
| news | 2028 US Presidential Election Odds (Winner) - DeFi Rate | https://news.google.com/rss/articles/CBMifEFVX3lxTE5saTRjNEJqa2hnV0lwMDFacEhmNFM4YmlucmxSdXZpNFdhTWw0TW9RMzIwT2w4WTJJWXlXMHdJZkJCd0drN1lCMHdhSEYzRE44LU9yZF81VDdOdWxXVnNlU0F1cTBvRDY4bmd0WGlVNlZrM3pISGhlZGRZbm4?oc=5 |
| news | Kim Kardashian Previously Warned Husband Kanye West About Possible Presidential Run - People.com | https://news.google.com/rss/articles/CBMiiwFBVV95cUxQd21wUG9aa3RUOURpd3B5bFgxQlN6VnlEbE8zbEtQaXdWNEVyN2VrTnNCT1FObU1mX3ItbVJocS1NTlp4TUYyWkRTcjczelp1bFhvSzYwQTJ3bng5VUM0U19Uc2ZIUkk5TDFzQnVDdGZmR2E1d3F0aWk4czlUWGhWcjV4bE1hOFZJT3A0?oc=5 |
| news | Kris Jenner Urging Daughter Kim Kardashian to Consider Pivoting to a Career in Politics - National Enquirer | https://news.google.com/rss/articles/CBMiuAFBVV95cUxNVWpzTTNldVBrbV9GdUd5MG5pUGZTR203MzFrRVhseW9OUFIxMHJkWGx1Q2VnTU9fM2UzaTBNQmJCb29XUzZSTlBFZV8tbVpxc2dxREp1ODJRTVE3TllQY2FkMXBDUjI3LTBrSnRPeWVrZWpJSHI2Y0U0bEoyM3BJQnRBRTVkRkw0VWNEUXZ1ZUJNTFp0dl9qRUN2QmJMN08tLXlTSHBWYzJCOEJrVDlINFRzaDM3cFFw?oc=5 |

### LLM Decision
- Action: `BuyNo`
- Probability YES: `0.0003`
- Confidence: `0.7200`
- Edge: `0.0062`
- Reasoning: There is no meaningful evidence that Kim Kardashian is preparing a 2028 presidential campaign, seeking a major-party nomination, or building the political infrastructure needed to win. Her celebrity and wealth give her some theoretical optionality, but winning the US presidency would require first becoming a viable nominee or mounting an unprecedented independent campaign. The supplied evidence is mostly about other 2028 contenders, Kanye West's failed political efforts, or Kardashian's business and political-adjacent commentary, none of which materially supports a win. The market price of 0.65% appears too high for such a remote outcome.

LLM raw output excerpt:

```json
{
  "action": "buy_no",
  "probability": 0.0003,
  "market_probability": 0.0065,
  "edge": -0.0062,
  "confidence": 0.72,
  "reasoning": "There is no meaningful evidence that Kim Kardashian is preparing a 2028 presidential campaign, seeking a major-party nomination, or building the political infrastructure needed to win. Her celebrity and wealth give her some theoretical optionality, but winning the US presidency would require first becoming a viable nominee or mounting an unprecedented independent campaign. The supplied evidence is mostly about other 2028 contenders, Kanye West's failed political efforts, or Kardashian's business and political-adjacent commentary, none of which materially supports a win. The market price of 0.65% appears too high for such a remote outcome.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Kim Kardashian’s Skims Is Worth an Extra Billion Dollars",
      "url": "https://news.google.com/rss/articles/CBMinwFBVV95cUxNby03MjJ6YWRmeE1KNzFSNC1JZ0lNNWNlVmhDVi16cGRIMUxEdzBjSHQ5Vk1qOFZZUWhBWVBvT0hqQTY5SGg1amxRWWM3eFNDTDJqcjhuTWJpY011OGxHTjJsNXQtbERPMGtid0w1cTY3dW0tVDR0SkZldWRZYWtlUkxKVy1CUG51aEdCbklOeU16TDc2dzFJbUttcWhPd3c?oc=5",
      "summary": "Kardashian has major wealth and public prominence through Skims, which could theoretically provide visibility and resources."
    },
    {
      "source": "news",
      "title": "How Do Kim Kardashian and Kanye West's Political Views Match Up?",
      "url": "https://news.google.com/rss/articles/CBMickFVX3lxTE02YzRwMkdjMWNGXzV1M3p5WHFLakUzY2VBODBKVzZkVjZuSHBBLUpTaDZzSUFqM2RIZDJtV0hwNVo1aTU1VzlYcGpUUHlBZlNxVnpDcjZXUWRtemR1a2M2SzE1UXFvSVBZYk9aSVJTR3l5QQ?oc=5",
      "summary": "Shows Kardashian has been publicly associated with political issues, though not with a presidential campaign."
    }
  ],
  "opposing_evidence": [
    {
      "source": "news",
      "title": "Kanye West election: How many votes did he get?",
      "url": "https://news.google.com/rss/articles/CBMiX0FVX3...
```

## 47. Will Roberto Sánchez Palomino win the 2026 Peruvian presidential election?

- Top market ID: `947289`
- Condition ID: `0x2cd24d17f5680dc6e7b7d67c712a223ae85550745597e81bd2d2b8d073443951`
- YES/NO price: `0.0005` / `0.9995`
- Duration: `73252 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/fd22de04-0e2b-45db-a256-21de41b1b395.json`

### Market Selection
- Selected ID: `947289`
- Selected condition: `0x2cd24d17f5680dc6e7b7d67c712a223ae85550745597e81bd2d2b8d073443951`
- Selected question: Will Roberto Sánchez Palomino win the 2026 Peruvian presidential election?
- Matches top market: `true`

### Search Plan
- Keywords: `Roberto Sánchez Palomino, 2026 Peruvian presidential election, Peru presidential election 2026, Roberto Sánchez 2026 candidacy, Peruvian general election 2026`
- Queries:
  - Roberto Sánchez Palomino 2026 Peruvian presidential election
  - Roberto Sánchez Palomino presidential candidate 2026 Peru
  - Peru 2026 presidential election candidates Roberto Sánchez
  - 2026 Peruvian general election Roberto Sánchez Palomino
  - Roberto Sánchez Palomino election polls 2026 Peru

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Roberto Sánchez Palomino 2026 Peruvian presidential election | 10 | 15 | news:ok(15), reddit:failed(0) |
| Roberto Sánchez Palomino presidential candidate 2026 Peru | 10 | 15 | news:ok(15), reddit:failed(0) |
| Peru 2026 presidential election candidates Roberto Sánchez | 10 | 15 | news:ok(15), reddit:failed(0) |
| 2026 Peruvian general election Roberto Sánchez Palomino | 10 | 15 | news:ok(15), reddit:failed(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Peru's 2026 Presidential Candidates: Keiko Fujimori and Roberto Sánchez - AS/COA | https://news.google.com/rss/articles/CBMiowFBVV95cUxQdUFSUkxnNXFrREoyM1BOTExHSDc0eHlna29YLU9XdmUxOUdMY285dUpEbUFBQTBRMExucEtiOFlMWmRXQUVYSnNZcjFURWZLSkZyWlBoUHAxek9CZHVIMjM5cjN5UXpGUE5tdjFxYzZPTEgxVTRnY1dPQ1U1a1EtVlRsSUdGOUlRNUItdlNFMTNubFJZQUZTeDRhSnNkN0JOX3B3?oc=5 |
| news | Keiko Fujimori and Roberto Sánchez Palomino to compete in Peru runoff - Buenos Aires Herald | https://news.google.com/rss/articles/CBMiqAFBVV95cUxNX0RSWERQSGVqaUxlQVd6NXItNEdHZXd6X1ZHUGFaLWp3UDh5VmZJUkFobllQdWhFZDYyekVXZjlhX2dHZTA2aS1xTkpydTJiSGZEUFRFUVRTdUoyN1ludnFpVWwyWTM2Wk1TcVJfSTNWRXdBU0k2WmZZcXhWd21KaUc1MjM3ekVzYV9NS1BZSXl1Q3BING1OU0F2TlNtS09DYTNfTHhSd3U?oc=5 |
| news | Peru Presidential Elections: Fujimori Leads by Minimal Margin, Sánchez Demands Recount - Orinoco Tribune | https://news.google.com/rss/articles/CBMisgFBVV95cUxQQTVsRVlYQUlmQ2ZyUHh1cWd4ZkpsbmhSZDVVRFRyTXFrSnpja3pIbTNrNVZIYk54UnFuMm9SSUVzLVppajNZclBfZExlZnAySGFfRWJjRTE1NHl4c09LRXN2alBMaUwtRk5FNXYxREVodm0tZXpBOENhR1hmbGJlbjJYaEZsRjhmWk5wd1k5cXNiMTREUHlEUkhaaGh0UGJvZ2FiWXlfZ19MSEdZcGF4WWRR?oc=5 |
| news | Peru 2026 Elections: Follow ONPE's live second-round results at this link - Agencia Peruana de Noticias \| ANDINA | https://news.google.com/rss/articles/CBMitwFBVV95cUxPbzJlMTdMcmRBNGFYSFFCZEs2M0c3bEFyeHVXQTVBSG5Wbjl0SXYwMVVJNHB4bDNhSjl5N3FaWklHYTZjcm1rcF9zQWxXcmRwTmtLZmZuZ3YxZnIxdlI3UGJIdC1YRGdBSFVIY0FWRlFySllpQmJkTmJZTHFyTzRyWmwweEZGcHc5a1U0VWs0dWlFNzlJaXJFdEQ4cmJaYUk2N0l3aGhQMmg2RElFdFlfdTdKU0JZWWc?oc=5 |
| news | Washington meddles in Peruvian election with runoff too close to call - World Socialist Web Site | https://news.google.com/rss/articles/CBMiaEFVX3lxTE9RUDV6Sk8ybEtaSEVHcWp4VEtwSGk5RkRxdEdrMjgyYVVqT1RqeU5XUExERVN1NTVkTEFHUU9fTEVwOWlxQVN0NHlTSWNRQXVtZTNnMG5ybHczcGNhUTBRS2lrUVV6X2dW?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0002`
- Confidence: `0.7800`
- Edge: `-0.0003`
- Reasoning: The evidence overwhelmingly indicates that Keiko Fujimori, not Roberto Sánchez Palomino, was declared the winner of Peru's 2026 presidential election. Multiple outlets report Fujimori winning or being declared president-elect, while pro-Sánchez evidence mainly concerns a tight count, temporary lead changes, recount demands, or legal challenges. Given the market already prices Sánchez at essentially zero, the remaining edge is too small to justify a trade despite the outcome appearing very unlikely for Sánchez.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.0002,
  "market_probability": 0.0005,
  "edge": -0.0003,
  "confidence": 0.78,
  "reasoning": "The evidence overwhelmingly indicates that Keiko Fujimori, not Roberto Sánchez Palomino, was declared the winner of Peru's 2026 presidential election. Multiple outlets report Fujimori winning or being declared president-elect, while pro-Sánchez evidence mainly concerns a tight count, temporary lead changes, recount demands, or legal challenges. Given the market already prices Sánchez at essentially zero, the remaining edge is too small to justify a trade despite the outcome appearing very unlikely for Sánchez.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Roberto Sanchez overtakes Keiko Fujimori in Peru presidential race - Reuters",
      "url": "https://news.google.com/rss/articles/CBMitAFBVV95cUxQR3ZYbGptYWhfM291NUpzU2pLeG9JS3BHelAxeUExUFloNGN5RnVwVnhqMWktUzJ0VzZyeThjYm95YUVJUjZ3NHU3ZVpxWE16cnBtNEZaa1hrM24tSl9qYUlyM0poZzZ1SU4wZTcxbkVoX3pJQkJlaXdxNnpJZVNVTE45U1daZ0pTTUdONm5faU9JdV9nUERISkVfMXBrYzNia05UMm5VS29oYmdNSnJjRTRIdUk?oc=5",
      "summary": "Reported Sánchez overtaking Fujimori during the count, showing there was at least some point where he appeared competitive."
    },
    {
      "source": "news",
      "title": "Leftist Takes the Lead in Peru’s Presidential Election After a Dramatic Late Vote Surge - ColombiaOne.com",
      "url": "https://news.google.com/rss/articles/CBMikwFBVV95cUxOcjU2TUozdEpiZUlQLUF3UmlHeUxtSU80ekxxVGNKY2otb3FUWUhtMFlWRm9ocm1LMmhxQVduTjRlajJOVC1MS3dsR18zOE02bnJVVXhVS01Db19kSnFiQjMwTkQ4alRjMFQ2TllpamNucTFqZjlQYWQtMmJDY1Uta2otdjh0eVRPczNtemtGSllOWUU?oc=5",
      "summary": "Sánchez reportedly took a late lead during vote counting, supporting the possibility that the race was initially close."
    },
    {
      "source": "news",
      "title": "Leftist candidate challenges Fujimori’s win in Peru - Free Malaysia Today",
      "url": "https://news.google.com/rss/articles...
```

## 48. Will Vivek Ramaswamy win the 2028 US Presidential Election?

- Top market ID: `561248`
- Condition ID: `0x64396449b471b10b006285fa49dd9a5df535694de7b4c703fdeb0d88d5c4cd33`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `62176 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/9907070c-87d1-4163-9642-d0cb0f3dd29f.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561248`
- Selected condition: `0x64396449b471b10b006285fa49dd9a5df535694de7b4c703fdeb0d88d5c4cd33`
- Selected question: Will Vivek Ramaswamy win the 2028 US Presidential Election?
- Matches top market: `true`

### Search Plan
- Keywords: `Vivek Ramaswamy, 2028 US Presidential Election, Republican nominee 2028, 2028 presidential winner, US president 2028`
- Queries:
  - Vivek Ramaswamy 2028 presidential election prediction market
  - Will Vivek Ramaswamy win the 2028 US Presidential Election
  - 2028 US Presidential Election winner odds Vivek Ramaswamy
  - Vivek Ramaswamy Republican nominee 2028 odds
  - Polymarket Vivek Ramaswamy 2028 president

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Vivek Ramaswamy 2028 presidential election prediction market | 10 | 15 | news:ok(15), reddit:failed(0) |
| Will Vivek Ramaswamy win the 2028 US Presidential Election | 10 | 15 | news:ok(15), reddit:failed(0) |
| 2028 US Presidential Election winner odds Vivek Ramaswamy | 10 | 15 | news:ok(15), reddit:failed(0) |
| Vivek Ramaswamy Republican nominee 2028 odds | 10 | 15 | news:ok(15), reddit:failed(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Presidential Election Winner 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMigwFBVV95cUxPZkxlbXBTTHNoQTNEOE9EVTJGTUtMbTEybmxKUldCLTlLQkg1SmFGZndjQXVGUFRGUzV0SzNydDdmSXBQS09XYXYxUjVSY0JxclBkYkVpTGlLS1N4UEloRlZ4QU1Pd2NLRlFSazl5SlE3MGlZVms3X1hyYUkzalNCX3pLQQ?oc=5 |
| news | Vivek Ramaswamy - 2026 Election Polls & Odds - City & State New York | https://news.google.com/rss/articles/CBMiggFBVV95cUxNaUJhWHhDb3lzTHpQYk53T2RWbUM4N1E1Mkw3d3N6Zkp2eG5hZjlBYmlHVVZGUkhlc0JsMVVTWGFsNlhTQ1NWbzlCTEZtQUVUbWMzdXhKbkNod19NQXF0dHpMN3pfWTdSbzJoeXVmdzBER2J5OTJ6bzN2M1R0LXcxWkZn?oc=5 |
| news | 2028 US Presidential Election Odds (Winner) - DeFi Rate | https://news.google.com/rss/articles/CBMifEFVX3lxTE5saTRjNEJqa2hnV0lwMDFacEhmNFM4YmlucmxSdXZpNFdhTWw0TW9RMzIwT2w4WTJJWXlXMHdJZkJCd0drN1lCMHdhSEYzRE44LU9yZF81VDdOdWxXVnNlU0F1cTBvRDY4bmd0WGlVNlZrM3pISGhlZGRZbm4?oc=5 |
| news | Grok AI predicts the 2028 US election: The President–VP duo it picked will surprise you - The Times of India | https://news.google.com/rss/articles/CBMi9gFBVV95cUxPdUNCb2xHNDNxRXJPc1VLdnBxeWp4SEF0NnN0cmN1bVhZZ0c4OE9RRWFOUmdrTEw2eWNkWFBnNFFoaHhidUU0UTJTMFplMlluZjZzRS01Q3BTVWRmSWNaZkdrbEhER0tDeE4xTzVXb1VNMi1PM3FHUlQ3Ym5XdXgzcnh4Z0RVUGNLUVhsVWpNS2NlQ0ItNFQ3YzdsdUdaZGlqS2tGNkxwNWRfOHFNODdITGJkSmhsSGIzRl9RazlZTDBhVF94UmJsRWkyQnozbmRGRDJMbDg3anZuUVBCSmRJUlJfUnhsN1ZnQ1ZCaVFBbHQzclNtWWfSAfsBQVVfeXFMUEFNMHU1SHlvRmlHUlQ4WFpGLThTMjVRdHFHd2dfdXZXWmU1dUFxQUVpTG9RdnROU0pfNEhqZTdNSlNNeDFXZVBVNjBQOHJqN2hsMzB2b25pcFUwVElGdkh0NG1wQUFRektBZkY1VXJsOXEtcGZTWFV2YVR3VDAxbXZaWm5RbWVLN3hTZ0pkWUREWk9TaEZfRmI4SldVRXFxNUJfYlNkckxDdGNHdGxRNzRfXzBRZ1BZVFloa3R0bFBSRWdiZzVQOHJ6Tjg5bjBjUUpLN0VSdjV5UFMyX1lJWFJaSURkcXJ5OUlDRnVEckItUFhCazVnaktkUDQ?oc=5 |
| news | 2028 Election Odds Out From Polymarket: Vance Tops List At 27%, Trump Has 5%, Here's What Voters Say In New Poll - Sahm | https://news.google.com/rss/articles/CBMi7wFBVV95cUxNYUIydjBRSUN4WWVIRFM1Vkl0SDV2NnFmek51M1FBVEZVS2Jlblh0bDNGbVY1NldkTGFlYXlNMUp2MVZoRDlXc0xodXRkazRTVm82a2wzUXVMX3JnX2R4TVlKRGRVMzhkNkFJalpBUHF5ZkhOTGlCVFdiWWVKTUpGdktYWXJFRVJ6SVB2RUh1NTl2UXpVTFlaMmFaWUx0RHJ2N0UyUjFZTDROeTdlckhyU3NOY0lYaGRud2pOUnpycW5aQnRmSmM1LU16VW5mUGZ1MzZkenhMX3RUNnFEVkF1ckh1UUhGTldVRGJtTlQ5QQ?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0050`
- Confidence: `0.3500`
- Edge: `-0.0015`
- Reasoning: Vivek Ramaswamy has some national name recognition from the 2024 GOP primary and remains a plausible future Republican contender, but the current evidence points to other Republicans, especially JD Vance and Marco Rubio, being much better positioned for 2028. Ramaswamy also appears tied to 2026 Ohio ambitions, which may reduce the likelihood of a serious 2028 presidential run. At a market price of 0.65%, the contract is already pricing him as a very long shot. My estimate is slightly lower, around 0.5%, but the edge is too small and the evidence too early/weak for a trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.005,
  "market_probability": 0.0065,
  "edge": -0.0015,
  "confidence": 0.35,
  "reasoning": "Vivek Ramaswamy has some national name recognition from the 2024 GOP primary and remains a plausible future Republican contender, but the current evidence points to other Republicans, especially JD Vance and Marco Rubio, being much better positioned for 2028. Ramaswamy also appears tied to 2026 Ohio ambitions, which may reduce the likelihood of a serious 2028 presidential run. At a market price of 0.65%, the contract is already pricing him as a very long shot. My estimate is slightly lower, around 0.5%, but the edge is too small and the evidence too early/weak for a trade.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Who Might Run for President in 2028? The (Very) Long List.",
      "url": "https://news.google.com/rss/articles/CBMijwFBVV95cUxPMmVkZi1DUlctX3Fuc3Z6TktxTnN0b1BIQ0tzODNuVFlVdnJCRE1EeXpVTkZ6QjZKd1NkRnEybmU4X2dQRGFTMUVRRTEzZkNjVWpaamhwZXRUTGJJalhPbjk1aGtuSlJuQ0ROb0FUcTJOYWFOUHRicWlkRURCOWo0ZE1NcWJnUFVmWHkwZ0lhdw?oc=5",
      "summary": "Ramaswamy is among the broad set of nationally known Republicans who could plausibly be discussed for 2028, giving him a nonzero chance."
    },
    {
      "source": "news",
      "title": "2028 Republican Nominee Odds for President",
      "url": "https://news.google.com/rss/articles/CBMigwFBVV95cUxNSWc4eWU4d3p5UDMyWUtNTlA0eUlIMktvQkJVaE9KaXhCMXZkU29yRzFKc0NhOUstUHhJdDc4aE9USlBLTGhNMUJjNlV5WXBXZWNxT25NTFpVbEZFa1Bydk5XU05hcnQ3ZzZ0Ri1lcW94Uld0VjRZS0F3UTM3WUhMSzRrSQ?oc=5",
      "summary": "Prediction-market style nominee odds include a wide Republican field, implying Ramaswamy has some residual path through a GOP primary upset."
    },
    {
      "source": "news",
      "title": "Vivek Ramaswamy - 2026 Election Polls & Odds",
      "url": "https://news.google.com/rss/articles/CBMiggFBVV95cUxNaUJhWHhDb3lzTHpQYk53T2RWbUM4N1E1Mkw3d3N6Zkp2eG5hZjlBYmlHVVZGUkhlc0...
```

## 49. Will John Thune win the 2028 Republican presidential nomination?

- Top market ID: `561993`
- Condition ID: `0x7190eccbd0677d5d0ae8cdf598b37e945a346915c666dda11468dc9970657a56`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `63347 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/f9e7f30e-bd76-4fac-864f-6df8ad2d7632.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561993`
- Selected condition: `0x7190eccbd0677d5d0ae8cdf598b37e945a346915c666dda11468dc9970657a56`
- Selected question: Will John Thune win the 2028 Republican presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `John Thune, 2028 Republican presidential nomination, 2028 GOP nomination, Republican presidential primary 2028, John Thune 2028`
- Queries:
  - John Thune 2028 Republican presidential nomination prediction market
  - John Thune 2028 GOP nomination odds
  - 2028 Republican presidential primary John Thune
  - 2028 GOP nominee prediction market John Thune
  - Will John Thune run for president in 2028

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| John Thune 2028 Republican presidential nomination prediction market | 10 | 12 | news:ok(12), reddit:failed(0) |
| John Thune 2028 GOP nomination odds | 10 | 15 | news:ok(15), reddit:ok(0) |
| 2028 Republican presidential primary John Thune | 10 | 16 | news:ok(15), reddit:ok(1) |
| 2028 GOP nominee prediction market John Thune | 8 | 8 | news:ok(8), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Republican Presidential Nominee 2028 Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxQdUx0eFBhRGhYdWNMbVBQWDlfUnhJbHB3Z0tSY2dmSHlEQU52dWFBRUlTU0dEcnZhMzRwRC1LRm1udUFMQXRfeHdfU19YMXJoN1hNU01SZVB0TzdXRXRYNUhQVlhkbDdXRUg4NVJsNGtCZ0FYb0ZuZ3lhbElPS25CcXJFa1JJd00?oc=5 |
| news | Who Trump Announce as Next Attorney General? - DeFi Rate | https://news.google.com/rss/articles/CBMiggFBVV95cUxQdEM2X2xwMXRhMjBlc0Nvd1pkQzVHY2NfVWdYSGNvLXdrcDkxYWd4U2dZQ3Uxaklqa0JYUTVOUDgxWUYwVS1TN1g2TGR1SjI3U2hTWTRhU0hSMEd4RXBJV2Uyc05MbGkwTmctVlh3Qkl1Nlp5UlM4SnhUUXNGMU9VbG53?oc=5 |
| news | 2028 Republican Nominee Odds for President - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxNSWc4eWU4d3p5UDMyWUtNTlA0eUlIMktvQkJVaE9KaXhCMXZkU29yRzFKc0NhOUstUHhJdDc4aE9USlBLTGhNMUJjNlV5WXBXZWNxT25NTFpVbEZFa1Bydk5XU05hcnQ3ZzZ0Ri1lcW94Uld0VjRZS0F3UTM3WUhMSzRrSQ?oc=5 |
| news | Opinion \| My 2028 Presidential Election Fantasy - WSJ | https://news.google.com/rss/articles/CBMif0FVX3lxTE12LUQtek9OR2Z6WDN1X1RtbWFXa2kzc0NLenhRWjZRSkhubG1YT1VrdENfTEhlN3REUUpHLVlvQ2o0VEdyenJySW5rQTh2S05NcklVUmpEaFFHOWhMdDA5LWJMTTFnQmlVQ2RXQzUxYkR5WE9USU5BNzlobXpZNnc?oc=5 |
| news | Kalshi 2026 Senate Prediction Market Prices - 270toWin.com | https://news.google.com/rss/articles/CBMikwFBVV95cUxNMjZCYmRMZXMwb0VSemVabWhoYW1BVlZGS0MtVjVmYmFJMk5IV2pMby02TVBUb0dyS2JqbzBkeDZmemw1ZXJlbjR1aTZfcEdYTGdld0xrM0tJTmhOUHpfRFdmd2JhdXhjbkVJVTl2ZG9lQm54U3VqSFlQc2l2Qi1XNmpDcC1FOWZqbUJjTzlhX096NkE?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0040`
- Confidence: `0.5600`
- Edge: `-0.0025`
- Reasoning: John Thune has high institutional standing as Senate Republican leader, but there is little evidence he is positioning for a 2028 presidential run or has meaningful support in the GOP presidential electorate. The available evidence points to a MAGA-aligned field led by figures such as JD Vance and Marco Rubio, with other Trump-aligned politicians also being discussed. Several items instead highlight pressure on Thune from Trump/MAGA forces and even speculation about threats to his Senate career, which is inconsistent with a viable path to the nomination. The market price is already extremely low, and the edge is too small and uncertain to justify a trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.004,
  "market_probability": 0.0065,
  "edge": -0.0025,
  "confidence": 0.56,
  "reasoning": "John Thune has high institutional standing as Senate Republican leader, but there is little evidence he is positioning for a 2028 presidential run or has meaningful support in the GOP presidential electorate. The available evidence points to a MAGA-aligned field led by figures such as JD Vance and Marco Rubio, with other Trump-aligned politicians also being discussed. Several items instead highlight pressure on Thune from Trump/MAGA forces and even speculation about threats to his Senate career, which is inconsistent with a viable path to the nomination. The market price is already extremely low, and the edge is too small and uncertain to justify a trade.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Plans to End Government Shutdown Fail in Senate for 4th Time",
      "url": "https://news.google.com/rss/articles/CBMifkFVX3lxTE40UjFKSWRYRHJEUkN4ZnhMVVBEU1ctY0t6bXZEUWJZSmdwZmhBQUw4M2lYZmVmVHk1Yy1mZDQ3M0pvWUx5NWlkby1VTEd5WjhDQjV0SGVOb0YwUjBYc2Y0S1NNaGdlaTMtM05HdmZRRXI5SDhidTYxZy1hekR3QQ?oc=5",
      "summary": "Thune's role in Senate leadership keeps him visible in national Republican politics, which is a minimal prerequisite for presidential speculation."
    },
    {
      "source": "news",
      "title": "D.C. Memo: Trump-backed SAVE Act ties up U.S. Senate",
      "url": "https://news.google.com/rss/articles/CBMilgFBVV95cUxPd2x5U0hhd2h0VUhBd3VxUXlhMUNFYWwzNFljN2NEV1p6Q0hNZ3RMd1U4Uk5hcmVENzJ3eXQtMWFLVW40QjNKV3o3SVBaczZlWVQtd0NqeVRlN2dtdThOdGJEZm1mdzN6SmN2enZUTG9uNnRkbEFNZmdpNDRqREhwOU1qYnhqR3ljRVE1VE1nNjlWanJEOHc?oc=5",
      "summary": "Coverage of Senate maneuvering shows Thune remains a central Republican legislative figure, though not necessarily a presidential contender."
    }
  ],
  "opposing_evidence": [
    {
      "source": "news",
      "title": "Vance Wins CPAC Straw Poll, but Rubio Gains ...
```

## 50. Will Gina Raimondo win the 2028 Democratic presidential nomination?

- Top market ID: `559670`
- Condition ID: `0xcb239105ed21a2420ba4d85090b9bc32755c56601ffdc528afd17fd6282fe930`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `65307 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/782c52e3-4e59-4202-89d0-ede564589369.json`

### Market Selection
- Selected ID: `559670`
- Selected condition: `0xcb239105ed21a2420ba4d85090b9bc32755c56601ffdc528afd17fd6282fe930`
- Selected question: Will Gina Raimondo win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Gina Raimondo, 2028 Democratic presidential nomination, 2028 Democratic primaries, Democratic nominee 2028, U.S. presidential election 2028`
- Queries:
  - Gina Raimondo 2028 Democratic presidential nomination
  - Gina Raimondo 2028 presidential campaign
  - 2028 Democratic presidential primary candidates Gina Raimondo
  - Democratic nominee 2028 prediction market Gina Raimondo
  - Gina Raimondo odds 2028 Democratic nomination

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Gina Raimondo 2028 Democratic presidential nomination | 10 | 16 | news:ok(15), reddit:ok(1) |
| Gina Raimondo 2028 presidential campaign | 10 | 21 | news:ok(15), reddit:ok(6) |
| 2028 Democratic presidential primary candidates Gina Raimondo | 10 | 20 | news:ok(15), reddit:ok(5) |
| Democratic nominee 2028 prediction market Gina Raimondo | 10 | 11 | news:ok(9), reddit:ok(2) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Markets bet on whether Gina Raimondo will be the Democratic Presidential nominee in 2028 - Quiver Quantitative | https://news.google.com/rss/articles/CBMivgFBVV95cUxPMEZlWjBoSkNVY3VTUlFneGpQSWtGNjh1S19xckw2bGpzRGo4ZzFaY1l5cDB4UmJxU2h1czZZS0V5d0g0QjJHZng1YnNXTmowNGh5ZHFMWGt0UTJTT1VUT19wT2ZyYVhSSktGTXNLWUR1TDlRNjZKb3gtcG9YVEhQY0JjY3pjS3UzSWQtcHJ0X3IyME14Q0lFRUxsbEpZcDlsS2NCcjI0NmY4dHlVTjJ2N3FuN21xdGNZZWotWUln?oc=5 |
| news | Raimondo backs away from 2028 presidential run - Politico | https://news.google.com/rss/articles/CBMihwFBVV95cUxPRXNuaE9LS3NZTTYwbVNuYlc3WXEwd1NhdzZiMEFzRW9vWENXSF8tbk84QzI4UnJ0TmpIVUh0cFF6TE9adTFNdDRzVE5TQVlrN2pNQm5SaDV4N2t0enhwb1RLbllhbkR1V3BNNlNyVVpCM05QaHd4OVlIMnBNd1g5Zlp6ejRNMFk?oc=5 |
| news | ‘Politics is in a crazy place right now’: Gina Raimondo won’t run for president in 2028 - The Boston Globe | https://news.google.com/rss/articles/CBMiigFBVV95cUxQMmFTcE1LSXdOQTRuTUFGWU55NDh0TTRWeEZTSS1zSXpaTWk1WFpqNmQxTGtXZl9iOGZvTl9hOXl3dVk3UFNtZUU2QkpGRld6V1k0MHdPbnNSR0hXd3JJWlVvWTB1NUJ6N2xqakQwTnVOaWw0WU90cUx0a0VqUmVkdHFoRnpzZG8yaVE?oc=5 |
| news | Gina Raimondo says she won't seek presidency in 2028 - WJAR | https://news.google.com/rss/articles/CBMivAJBVV95cUxNUkZ2NDNqS1ZXM1NOcDQ2VjhNeEJ2Wlk2WWhQdnFFdF8wRGJ5dmNoejJoajhfcXNKV1ZvbmttX1pZZ0ZnSHZJQ3hZXzc4bEkwOFdVSEdCcGlxY2czN2Z2TWU4TjUwVFlwOWxTQVJXUVM4Qk9FNGtUR0JSTUNqZlJ3S2k2RnZ6Si1VVW1XUVBPSktZdjB4MFd6T04ydy15WGJ0WUsybXJlUnNoSXMtbTdOQ3p0LURVSWN3TUdnYUJwY0JqcERxZGREemp4b05HcUIyZUNJMnFwNmZYZUxveWRuQzM1ZTdfVkRKeE9ZS1hCU2JVV2Y1RzhRalYtbEVDTW9KUzdiN09KRkhpcU5zaTNlVVJzb2ZMWGZhV3NzT210ZHpoRm1UY1hxdW5RU1ZoSmc0Z2FGdkpwYmZoWUZ3?oc=5 |
| news | Gina Raimondo is still interested in running for president in 2028: ‘It’s a job that I would know how to do’ - The Bosto... | https://news.google.com/rss/articles/CBMijAFBVV95cUxQSzlub2VuWWd3NHNwaDJsWkNqcDk1ZTF0c0FUaVJwcU82b1hlV1QtYXN3cTdad0Y4S2xjNEZobVNIWEJfSEI1RzJyQ2pDbmVQRFBlZE8yQXNSU3BYM2xqTWxIUE5kcDdGeU9qangxU0dlZTdpaTE4TkF5NFVIWmwyQUxiRS0xTVZFbUR5UA?oc=5 |

### LLM Decision
- Action: `BuyNo`
- Probability YES: `0.0030`
- Confidence: `0.6800`
- Edge: `0.0045`
- Reasoning: Recent reporting indicates Gina Raimondo has explicitly backed away from or ruled out a 2028 presidential run. Since winning the nomination requires first running and then prevailing in a crowded Democratic field, her probability appears below the already-low market price of 0.75%. There is some residual chance she reverses course, but the current evidence points strongly against her being the nominee.

LLM raw output excerpt:

```json
{
  "action": "buy_no",
  "probability": 0.003,
  "market_probability": 0.0075,
  "edge": -0.0045,
  "confidence": 0.68,
  "reasoning": "Recent reporting indicates Gina Raimondo has explicitly backed away from or ruled out a 2028 presidential run. Since winning the nomination requires first running and then prevailing in a crowded Democratic field, her probability appears below the already-low market price of 0.75%. There is some residual chance she reverses course, but the current evidence points strongly against her being the nominee.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Raimondo backs away from 2028 presidential run",
      "url": "https://news.google.com/rss/articles/CBMihwFBVV95cUxPRXNuaE9LS3NZTTYwbVNuYlc3WXEwd1NhdzZiMEFzRW9vWENXSF8tbk84QzI4UnJ0TmpIVUh0cFF6TE9adTFNdDRzVE5TQVlrN2pNQm5SaDV4N2t0enhwb1RLbllhbkR1V3BNNlNyVVpCM05QaHd4OVlIMnBNd1g5Zlp6ejRNMFk?oc=5",
      "summary": "Politico reports Raimondo has backed away from a 2028 presidential run, materially lowering her nomination odds."
    },
    {
      "source": "news",
      "title": "‘Politics is in a crazy place right now’: Gina Raimondo won’t run for president in 2028",
      "url": "https://news.google.com/rss/articles/CBMiigFBVV95cUxQMmFTcE1LSXdOQTRuTUFGWU55NDh0TTRWeEZTSS1zSXpaTWk1WFpqNmQxTGtXZl9iOGZvTl9hOXl3dVk3UFNtZUU2QkpGRld6V1k0MHdPbnNSR0hXd3JJWlVvWTB1NUJ6N2xqakQwTnVOaWw0WU90cUx0a0VqUmVkdHFoRnpzZG8yaVE?oc=5",
      "summary": "The Boston Globe headline states Raimondo will not run for president in 2028."
    },
    {
      "source": "news",
      "title": "Gina Raimondo says she won't seek presidency in 2028",
      "url": "https://news.google.com/rss/articles/CBMivAJBVV95cUxNUkZ2NDNqS1ZXM1NOcDQ2VjhNeEJ2Wlk2WWhQdnFFdF8wRGJ5dmNoejJoajhfcXNKV1ZvbmttX1pZZ0ZnSHZJQ3hZXzc4bEkwOFdVSEdCcGlxY2czN2Z2TWU4TjUwVFlwOWxTQVJXUVM4Qk9FNGtUR0JSTUNqZlJ3S2k2RnZ6Si1VVW1XUVBPSktZdjB4MFd6T04ydy15WGJ0WUsybXJlUnNoSXMtbTdOQ3p0LURVSWN3TUdnYUJwY0JqcERxZGREemp4b05HcUIyZUNJMnFwNmZYZUxveWRuQz...
```

## 51. Will Jasmine Crockett win the 2028 Democratic presidential nomination?

- Top market ID: `559692`
- Condition ID: `0x3cd6e52603d80ddbbdac9b1a4d43f9b7faa6aae4fae4d0fdfad3bd58454da7d3`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `74363 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/7f462383-9220-4bf7-8405-f531f117414f.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559692`
- Selected condition: `0x3cd6e52603d80ddbbdac9b1a4d43f9b7faa6aae4fae4d0fdfad3bd58454da7d3`
- Selected question: Will Jasmine Crockett win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Jasmine Crockett, 2028 Democratic presidential nomination, Democratic Party presidential primaries 2028, 2028 US presidential election, Jasmine Crockett 2028`
- Queries:
  - Jasmine Crockett 2028 Democratic presidential nomination
  - Will Jasmine Crockett run for president in 2028
  - 2028 Democratic presidential primary candidates Jasmine Crockett
  - Jasmine Crockett presidential campaign 2028
  - 2028 Democratic nominee odds Jasmine Crockett

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Jasmine Crockett 2028 Democratic presidential nomination | 10 | 16 | news:ok(15), reddit:ok(13) |
| Will Jasmine Crockett run for president in 2028 | 10 | 23 | news:ok(15), reddit:ok(20) |
| 2028 Democratic presidential primary candidates Jasmine Crockett | 10 | 15 | news:ok(15), reddit:ok(0) |
| Jasmine Crockett presidential campaign 2028 | 10 | 19 | news:ok(15), reddit:ok(16) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| reddit | Echelon Insights poll (March 10-13) has AOC tied with Cal. Gov. Gavin Newsom for 3rd place in the 2028 Dem. primary. Giv... | https://www.reddit.com/r/VaushV/comments/1jcxzkx/echelon_insights_poll_march_1013_has_aoc_tied/ |
| news | It’s already a two-person race for the 2028 Democratic nomination - Washington Examiner | https://news.google.com/rss/articles/CBMimAFBVV95cUxPNVh5VnkweTRLSm5ra1FvZ01ueHA5LXdGdVJkckdYeDFRTW1xd2NRcERnRXNjbkFMMDNHcDE2cS1KR0E5VmlndnpSQjh3UUt2SVlaV1p3RjZfU3JrV2Vsc2Vvb21oM2RGcWthSlVNT0dqNjN4OFBLd0pFVXlrT3llak9tMlJ1U3VQVFpZVXVudHNzWmRzdUwzSg?oc=5 |
| news | Who are the possible Democratic contenders for the 2028 presidential race? - NBC Los Angeles | https://news.google.com/rss/articles/CBMiqgFBVV95cUxNNnYyaGpkTU5ieWxXVzk1UVZaX3otT1Uzd2JXQS0tREwwNEctZFBNSkZPLWg0NHluUS1PUThGTDA5dnBpLVpoY0lPTUZpNjJHWVFpY0tqQnllRHNNMFBRQWlSYkR0UEtNQUlqQWViZS1IRkdnZU5PTnlaZENWeDRuWk9wVFAxdGt2UVl4RVVTUkllWU1yNFg5b2dkcmxScVRuTTRtckluRW5JUdIBsgFBVV95cUxQMExXYjZseEFYd1JTMEUzcG52MVFVQmY3c1hHUFpHQjVLa0FVZ2dGRUJHNnR3dWhQLUE3a3U3eTVFQXJ0ajJHRmVWbFdMeXNOc2UxTS1hN3NQMnJmZHVqY3FNRDZ6eUluODlPc2tjVXVBNC1jcEUwRjR6bE84aDJIcjNaUFc5TUpPczNJLUVZall4aHY0N2FqclNmTk5FVjVmNzBVX285YTJINFVMUzFSVFhn?oc=5 |
| news | 2028 Democratic Presidential Nominee Odds & Predictions - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxONVB6UnBBdFFvbV9OX0dhMER5VHNLa1B5ZHlxdnphY2hEWGtLclU5d1BJTGthVkJDVHBhcktNRWJMcHp2SXFFak1oR2U1UUN4N2Nua1I0X21pVVJ2YlpVcG82QnNmS3VpM1VQc3dnVmtlUmZpY3lHYjZuVG1yQm1hYktsMA?oc=5 |
| news | Jasmine Crockett says Democrats want ‘the safest white boy’ for 2028 ticket and have a specific candidate in mind - Yaho... | https://news.google.com/rss/articles/CBMihAFBVV95cUxQMWlNbmxlUktUb182WlNPS3d4SVhibTFiNV9leVpUcUtEUVpVcThQVS14alJVUGRGZVZGLWpNTkgxYW95WlFYcUx1R0JIRGhwRm1jT19IX3NMdEFTWnppbnJuRkJndGtXTTdRblpuNWZmNGpvampOLUtZbjFkemlmR1NHQzc?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0050`
- Confidence: `0.4300`
- Edge: `-0.0015`
- Reasoning: Jasmine Crockett has some national media visibility and is being discussed in 2028 Democratic chatter, but the evidence does not show meaningful elite support, polling strength, early-state organization, or a clear path to the nomination. Multiple pieces frame other Democrats as the likely serious contenders, and Crockett herself appears to be commenting on another candidate rather than positioning herself as the nominee. The market price of 0.65% is low but broadly plausible for a viral House member with a remote upside path, so the estimated edge is too small and uncertain to justify a trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.005,
  "market_probability": 0.0065,
  "edge": -0.0015,
  "confidence": 0.43,
  "reasoning": "Jasmine Crockett has some national media visibility and is being discussed in 2028 Democratic chatter, but the evidence does not show meaningful elite support, polling strength, early-state organization, or a clear path to the nomination. Multiple pieces frame other Democrats as the likely serious contenders, and Crockett herself appears to be commenting on another candidate rather than positioning herself as the nominee. The market price of 0.65% is low but broadly plausible for a viral House member with a remote upside path, so the estimated edge is too small and uncertain to justify a trade.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Who Might Run for President in 2028? The (Very) Long List.",
      "url": "https://news.google.com/rss/articles/CBMijwFBVV95cUxPMmVkZi1DUlctX3Fuc3Z6TktxTnN0b1BIQ0tzODNuVFlVdnJCRE1EeXpVTkZ6QjZKd1NkRnEybmU4X2dQRGFTMUVRRTEzZkNjVWpaamhwZXRUTGJJalhPbjk1aGtuSlJuQ0ROb0FUcTJOYWFOUHRicWlkRURCOWo0ZE1NcWJnUFVmWHkwZ0lhdw?oc=5",
      "summary": "A broad field for 2028 leaves room for lower-probability figures with national profiles, including members of Congress who could seek attention in an open Democratic primary."
    },
    {
      "source": "news",
      "title": "Rep. Jasmine Crockett Says Dems Already Backing ‘Safest White Boy’ for President in 2028: ‘One Specific Candidate’ | Video",
      "url": "https://news.google.com/rss/articles/CBMifEFVX3lxTE14TTR5OUxiV0lLMDltb1RYcWdNa21xN0NSaWxPR3dTMnVyRU1mWmtqOWl4eFFpVlU3RUhfSFZrWVR3cl9xTEtGMzhmVGNIZVZ2d1NUR2prTEpUR0ZaQmIyVml3Z2N1Q0NaenE1R1FORlppRm1TZnlVTkgxb3o?oc=5",
      "summary": "Crockett is sufficiently prominent to generate national political coverage about the 2028 Democratic field, which modestly supports a nonzero probability."
    },
    {
      "source": "news",
      "title": "Texas U.S. Senate Election 2026: Late...
```

## 52. Will the US confirm that aliens exist before 2027?

- Top market ID: `703257`
- Condition ID: `0x747dc809fb79e1b05be09c42d6179459a58de2ef3e40f02484a4e1260f741f75`
- YES/NO price: `0.0650` / `0.9350`
- Duration: `64634 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/8e252d1b-631e-4690-b31d-9adeed871adb.json`

### Market Selection
- Selected ID: `703257`
- Selected condition: `0x747dc809fb79e1b05be09c42d6179459a58de2ef3e40f02484a4e1260f741f75`
- Selected question: Will the US confirm that aliens exist before 2027?
- Matches top market: `true`

### Search Plan
- Keywords: `US government, aliens, extraterrestrial life, UFO disclosure, UAP disclosure, confirmation, before 2027`
- Queries:
  - US government confirms aliens exist before 2027
  - UAP disclosure extraterrestrial life confirmation US government
  - UFO disclosure 2027 prediction market
  - US confirms extraterrestrial life aliens prediction market
  - will the US confirm aliens exist by 2027

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| US government confirms aliens exist before 2027 | 10 | 20 | news:ok(15), reddit:ok(7) |
| UAP disclosure extraterrestrial life confirmation US government | 10 | 29 | news:ok(15), reddit:ok(20) |
| UFO disclosure 2027 prediction market | 10 | 15 | news:ok(15), reddit:ok(0) |
| US confirms extraterrestrial life aliens prediction market | 10 | 15 | news:ok(15), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Live Odds on the US Confirming Aliens Exist Before 2027 - DeFi Rate | https://news.google.com/rss/articles/CBMiakFVX3lxTE5CNUJpazRmS1BkQ2tsb0dENHhYV09nYloyUTRGOEhkUm9pVVFGTkdzX0RLS3hnYjBSTUh4OF92LWd0LUZ3OTlqQnpyVE1SSkZhaWRSQVNPNGZBOGVuQVU2NzFXQ2Q1SVFkSWc?oc=5 |
| news | Will the US Confirm That Aliens Exist Before 2027? - NEXT.io | https://news.google.com/rss/articles/CBMimgFBVV95cUxQQzI2aHY2amNzZkxPRXJzcGRfVlpIV25HeG4yQktaMXB4Ml8ycjhTUVlicUswdEZIU0I5OVNvcjEzTkhfNWdxWUNLSndXdjdPQmdCU1Ricy0ydWtFZ3ZqdGlGVmxILWNwMU1mX2NYaGF0MEpBQ3NtbGxnR2RZcDdvOWJPTy05emtQZnU5U1dycE0wZWVhTjhJZ0lB?oc=5 |
| news | Will U.S. Government Confirm the Existence of Aliens Before 2027? - Oddschecker | https://news.google.com/rss/articles/CBMizgFBVV95cUxOd3dITmdKc0lkUHQzZVhoM3pocEl5U0RFdlRWZVNGN3paa3FGWWg4SV9LVE1PVGpLNi1LLW5CSUx4OUFST0FFWDd5Y285WXp5NEhRS21JdGdpX1JpaW84cXZQcEp3LXRENjVzbjJOR0xGQ2wyYmtiUm9tX19wXzVwbnptaDNVamh0d193akdJT0NLRWxOWThTRGY5VkludDRReVMwVGpMdkE5blZkODZtakV6aks2REd2Mmt0MDR3dDlDQmF6SW5IdXhzWUZHdw?oc=5 |
| news | Will the US confirm that aliens exist by…? - CryptoSlate | https://news.google.com/rss/articles/CBMimAFBVV95cUxOdHhDRUFhcDJaVUFONjZ4ZEZNajhiT0NRVFlsVWtJYTdHYWVoWGhSNm9rRmVDb2o0QVZNYjhjTTk2akRhbjFLNWNlTEYxeVpYWV9VeFI0eU5NYnl1UUxzc0gwVWI2NmRVUVFjYmN2X2o1c052R3hTa3ZESzYyRXdxVmhxQk5hVDhHLWlaSk9OcHIxWGRWbU1yMw?oc=5 |
| news | Do Aliens Exist? What Predictions Markets Show After Trump Remarks - Newsweek | https://news.google.com/rss/articles/CBMikwFBVV95cUxNa2xWSXFpSnIwMlI5RXJYcnAtSGtfOW1KTDNqQjlWQWFsbFdvSGMtclBKWkpONnhwVDk4YnZhWUZrd1llcjdCdElERnBUY2RDV1d3MTdLZ3hVb29IRm82RVNOZ0NNLThFanJmZm9sV3Z0dDk5WEl0UWtXVm5aQU12bTVORjlhTHhpaEpDbVhmQnFiQnc?oc=5 |

### LLM Decision
- Action: `BuyNo`
- Probability YES: `0.0250`
- Confidence: `0.6200`
- Edge: `0.0400`
- Reasoning: The evidence shows renewed political interest in releasing UFO/UAP-related files, but releasing files is materially different from the US government officially confirming extraterrestrial life. Most cited items are about prediction-market activity or possible document disclosure, not substantive evidence that alien existence will be confirmed before 2027. With less than a year remaining and no credible indication of imminent official confirmation, the market's 6.5% YES price appears high.

LLM raw output excerpt:

```json
{
  "action": "buy_no",
  "probability": 0.025,
  "market_probability": 0.065,
  "edge": -0.04,
  "confidence": 0.62,
  "reasoning": "The evidence shows renewed political interest in releasing UFO/UAP-related files, but releasing files is materially different from the US government officially confirming extraterrestrial life. Most cited items are about prediction-market activity or possible document disclosure, not substantive evidence that alien existence will be confirmed before 2027. With less than a year remaining and no credible indication of imminent official confirmation, the market's 6.5% YES price appears high.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Trump Orders Release Of Files On UFOs And Aliens After Criticizing Obama - Forbes",
      "url": "https://news.google.com/rss/articles/CBMi4gFBVV95cUxPZTE5bF9UNEk3TkhuaTdvLS1VQ015UXNvNEhxNnVJWGV2X0VMMjVHQjNJSi1BM0MwVDAwRnJVYUZGRFRheWhNeHpZM2d1bVBTQXlyS2NmS3lqcHVrS2pQa1FXR3BLQ0I2aVBqcDdGWDM2cTI1b3NERVdLWDk2N3JURVh1QXI2dko2VUgwSnFLMGVab0hzbzIxeElMeW5OQmJGZVVIS0JfN2FnX3BFMXdWQVRBUXNYbVBwU29ZSnhLNUNKYUFIdlNUQ1dURThzRkNRR1o3Snd3Vjh3WUlMWkVzZDZ3?oc=5",
      "summary": "Reports that Trump ordered release of UFO/alien-related files, which could marginally increase disclosure-related probability."
    },
    {
      "source": "news",
      "title": "What are UFO files? Trump orders full disclosure on extraterrestrial life 'very soon' - The Times of India",
      "url": "https://news.google.com/rss/articles/CBMi6AFBVV95cUxNUmhhTzllVDY0WTg3ZU1xNFpSR0xyc0JLUTdLSkt4ZjNncWFNNUhrQ0FWQkNzLVZIeEtzU0VkNVB4VGw0SzBQT3ZidDZDcF84U0dPSlY4V2ZYa2VTT0R2RWYycU1nTkI3QmktVmMySkszT0RUUi13YWY1a2lySHpPVDlxR1Q3eVppYkJoVXFyRXBOTTdBMzE4LUlnc1dwUlNmRmJqUGxVai1KQlg5TVhfLXA5aGs0cUVFNGtJRHgtMG9Lc2xfdFZWU1AtYTQ3a1d6TXd1TVdJRDFtaFpSNzhBMjMtbDhWbmFC0gHuAUFVX3lxTE1COTczUnp6dDlwN2tQN1F6Q2ZuMTQ3WnVONUt6NFI0NE5XelpTRG9sb3NRMUg4eHFjMk5zVzlqdndubzRQaVF1bnhrSWpmSEdzVjZjYXhuUFBnM2ZnTVlwYWtFRk9YWVhEUTRudlJwb1FXVE9EQUtrWk1rNXJ...
```

## 53. Will Kristi Noem win the 2028 Republican presidential nomination?

- Top market ID: `561994`
- Condition ID: `0x5f1b1caf70eb994bfff2986727a05a3ac9f7ec8b0da4017f7732596d023e5a07`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `101567 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/aef17f39-a783-4d53-af98-075602dec3c1.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561994`
- Selected condition: `0x5f1b1caf70eb994bfff2986727a05a3ac9f7ec8b0da4017f7732596d023e5a07`
- Selected question: Will Kristi Noem win the 2028 Republican presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Kristi Noem, 2028 Republican presidential nomination, 2028 GOP primary, Republican nominee 2028, US presidential election 2028`
- Queries:
  - Kristi Noem 2028 Republican presidential nomination
  - Kristi Noem 2028 GOP primary odds
  - 2028 Republican presidential nominee Kristi Noem
  - 2028 GOP presidential nomination candidates
  - Republican presidential primary 2028 Kristi Noem

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Kristi Noem 2028 Republican presidential nomination | 10 | 20 | news:ok(15), reddit:ok(6) |
| Kristi Noem 2028 GOP primary odds | 10 | 17 | news:ok(20), reddit:ok(0) |
| 2028 Republican presidential nominee Kristi Noem | 10 | 27 | news:ok(25), reddit:ok(5) |
| 2028 GOP presidential nomination candidates | 10 | 34 | news:ok(15), reddit:ok(20) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| reddit | [Event] The Elephants in the Room | https://www.reddit.com/r/Geosim/comments/rt96bk/event_the_elephants_in_the_room/ |
| reddit | [EVENT] US Presidential Primaries, 2032 | https://www.reddit.com/r/GlobalPowers/comments/agdrau/event_us_presidential_primaries_2032/ |
| news | Analysis \| Ranking the 2028 Republican presidential contenders - The Washington Post | https://news.google.com/rss/articles/CBMiswFBVV95cUxNblp6MTJqekVrb0lJTm1sXzFub2tDR1lEN1dmRTUtLWp3R2VsZnZoOUtEeUVaT1ZSNnlaTUphUG9NU3NoV2tlaHprdGJnWHNoMjFkZ041dGtUM0NJVXJsa01xY2VuZnFrRk5SZTVsU1pBNG5BZnhadUpjUlltallZN2MzMGpwV2ZMRk5RS1pfa1Q3ZGYyei1nRmdmTzlmd2R1YzZINTlOR2V5TjVUUHBUZWJJbw?oc=5 |
| news | Ranking the 2028 Republican presidential contenders - The Guam Daily Post | https://news.google.com/rss/articles/CBMi1AFBVV95cUxNUk4yRzhldzQ2SE5pRjRORWYzZVgxWFVfNzFIbEJDbDRfR3BucTItdVhvMjFFLXJmelpoMmJDREQ0YW4ycVVPcEZIZ1k1VWdUVnUzaUZ5Njh1TTlHbWpnYUVGX3A4R1dBbVVIem9wLWs5b1BrckptWGpfVmZUUXpKek1xWkZPcG5NTDQtNm12U1BLc05XenpFd1lwVExFeV9DYlkwOTVfNVU0Vzc4UjJhZTh1RzZ1ZXFqQ2pzWTFaZEVTQlhXQ1VQd0Q4a3h0Wmg4cnAzcw?oc=5 |
| news | Who Will Lead The Republican Party in 2028? - Katie Couric Media | https://news.google.com/rss/articles/CBMimwFBVV95cUxQZW1BU1E5SURRUWZYRm1aRk1FZ3JoaDloNWF6RnBBbHhkU3hWYWhDU0VvODJCb3ZBbTlUMUxVVHFHcl9xXzF1OEJXWDF2b3pyUGhXalpUZTZWZmxhcGhTQzZ3LVhlak1UTk5ROWtpX3FqdURLMWY0VkdkOGxPTzJBX0JZXzlaOFQtYkRvbWRVOGVQQVk0TFVoMDdmMA?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0040`
- Confidence: `0.3500`
- Edge: `-0.0025`
- Reasoning: Kristi Noem appears to be a very long-shot 2028 Republican nominee. The available evidence points to JD Vance as the dominant early frontrunner, with other better-positioned figures such as Ron DeSantis, Donald Trump Jr., Marco Rubio, and Doug Burgum receiving more attention. Noem has national visibility and could remain in the conversation, but her political brand was damaged by the 2024 memoir controversy and there is little evidence of meaningful early donor, polling, or activist momentum behind her. The market price of 0.65% is already extremely low, and while my estimate is slightly lower, the edge is too small and uncertain for a trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.004,
  "market_probability": 0.0065,
  "edge": -0.0025,
  "confidence": 0.35,
  "reasoning": "Kristi Noem appears to be a very long-shot 2028 Republican nominee. The available evidence points to JD Vance as the dominant early frontrunner, with other better-positioned figures such as Ron DeSantis, Donald Trump Jr., Marco Rubio, and Doug Burgum receiving more attention. Noem has national visibility and could remain in the conversation, but her political brand was damaged by the 2024 memoir controversy and there is little evidence of meaningful early donor, polling, or activist momentum behind her. The market price of 0.65% is already extremely low, and while my estimate is slightly lower, the edge is too small and uncertain for a trade.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Potential 2028 GOP contenders already making moves",
      "url": "https://news.google.com/rss/articles/CBMibkFVX3lxTE1ZUWR5Z242UjFCTGIyR0p3VGpFcTZRaGJRQzFiVFN2ZW5UdExUVExiLVVMdDgyTE9Da1drN1YwSW1HMnd6V1NlQ3BzMllwbDMtSkRZRkZnX3pELW90dUwzdl9XMmVWZWFTaVl5dzJB?oc=5",
      "summary": "Early 2028 maneuvering is underway, leaving room for multiple Republicans, including nationally known Trump-aligned figures, to seek relevance."
    },
    {
      "source": "news",
      "title": "Trump: ‘We certainly have a good bench’ for 2028 presidential race",
      "url": "https://news.google.com/rss/articles/CBMiigFBVV95cUxOLTBvOFBqeE1kb1BjRENCdmFxVWZVSVNIU013b0NqZVF5amxzSk5WcDRPVVh1NUFTM3RHWm5SMWdiWHJzNlB4UmhNQ29qWkx2UVZ5dVVPdEFMaXVqSWxQOUJTbTcxdDVEcDdrc3pTcE1FX2xNR0drMXBkWW1nRW5HT3VUYWpNblpmWFHSAY8BQVVfeXFMTnBtUy1XRUVjMXpRdklqQU5sLVFWQU80T1VzWExBLUxBS1VJdk5leDZXS0tpSDFDRHBlM0dONjZydVBJWWktLWVkaVdBVjBvUGVMVVJkODctT2FSY2tzZExvazNYczU0VGFiMm9fT3VPMlZzcWJpOHBEblhQekxHU1NUUE9QQjF2TU5YQm5JbWc?oc=5",
      "summary": "Trump’s comments suggest a broad Republican bench, which marginally helps any Trump-aligned figure with national visibilit...
```

## 54. Will Greg Abbott win the 2028 US Presidential Election?

- Top market ID: `561249`
- Condition ID: `0x01dffa7abae7e5d9b7fb44b06d537c5ac932e2ca422ab4b53366672f5e2dc7d6`
- YES/NO price: `0.0085` / `0.9915`
- Duration: `94829 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/50c103d1-3827-4312-a56b-a20d06f039c0.json`

### Market Selection
- Selected ID: `561249`
- Selected condition: `0x01dffa7abae7e5d9b7fb44b06d537c5ac932e2ca422ab4b53366672f5e2dc7d6`
- Selected question: Will Greg Abbott win the 2028 US Presidential Election?
- Matches top market: `true`

### Search Plan
- Keywords: `Greg Abbott, 2028 US Presidential Election, Republican presidential nominee 2028, 2028 presidential election winner, Greg Abbott 2028`
- Queries:
  - Greg Abbott 2028 presidential election
  - Will Greg Abbott run for president in 2028
  - Greg Abbott 2028 Republican nominee odds
  - 2028 US presidential election prediction market Greg Abbott
  - Greg Abbott presidential campaign 2028

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Greg Abbott 2028 presidential election | 10 | 26 | news:ok(15), reddit:ok(11) |
| Will Greg Abbott run for president in 2028 | 10 | 21 | news:ok(15), reddit:ok(6) |
| Greg Abbott 2028 Republican nominee odds | 10 | 15 | news:ok(15), reddit:ok(0) |
| 2028 US presidential election prediction market Greg Abbott | 10 | 15 | news:ok(15), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| reddit | MMW: Greg Abbott Will Be Elected US President in 2028 | https://www.reddit.com/r/MarkMyWords/comments/1b588y6/mmw_greg_abbott_will_be_elected_us_president_in/ |
| news | Governor Abbott confirms run for 4th term, rules out 2028 presidential bid - WOAI | https://news.google.com/rss/articles/CBMinAJBVV95cUxOemI3SDRqVXd5NWpzaVl1Nk1VaERYck1RcEVDUVlRYy1abEQxYXZvRWJIY2hoVnJuTS13YjNYOUxGZTBnMmU0cWN1bTNoOG5KRm1qRWh6X1ZBeDlha0E3ZDlMQkhFR3ZfWml2MVk4bm9UbzlJT0NNaFBFMEFvVnNaUVdWWjAwbFJRbko2TFpEUkdqc3pKYVZSeTFyLUZacnR3UGI4Y1dtSjJBbENTaVJRY2wtbWowNndueHFnLTA5REpCSUlBMVh2NkN5eURoSDRYa2t5NF93bV8xNTZuVWdxMDFuTVVZazU0aTZ3Q1NVNTZWYmxxSDRhOFpvbmN5dmhnTTVtWldOdDc0aU9CQnZSZzl1LU9RRHhBRlJkTg?oc=5 |
| news | If Greg Abbott is going to run for president in 2028, it starts now. What's at stake at the RNC - Houston Chronicle | https://news.google.com/rss/articles/CBMingFBVV95cUxNdy1URllQdEZBTm9tRWZNUzZDSjVUZDJGcnUwUXlNdlIxVER4ME1hYWlxTFp5dUdrVUpSZ0NiYTR3NG9ZbE5nNEhlUEFQbXduVEVIbnMxa1JYSkVqbXRjdWNJOXFzRHN6Q25tTThwMjRFUEI3RU5yYWhrd0pyX01VdkZfeHVTWVZYS1NhdWhoZFNwQmFJYzQ0NGdIMUczUQ?oc=5 |
| news | Gavin Newsom fears there won’t be a presidential election in 2028 - USA Today | https://news.google.com/rss/articles/CBMisAFBVV95cUxQS2xzTTZ4RlBDclFPYWZTZXNJMXVsRnJub3JfRFc0dnFvMHEyWFpMYkhIOGkyU0k3TFAtNFFDaThkeE85UUt5QXdLWExrNzRpZ1JveFA5TG5mel94SGdsRDZjbDctY1ZQLWV4UHYtYWZmZUpJQWhvRnd0bkZLNHV2dnY2bTVNZUhFZ1I5NmFwN0ctNjJSWS1PNENoRk8xS1BLdTVMX1FIUk9scDVZYXFKLQ?oc=5 |
| reddit | 2028 Election but this isn't a Liberal Paradise | https://www.reddit.com/r/imaginaryelections/comments/12z3z0t/2028_election_but_this_isnt_a_liberal_paradise/ |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0030`
- Confidence: `0.6600`
- Edge: `-0.0055`
- Reasoning: Abbott's probability of winning the 2028 presidential election appears extremely low. The strongest evidence is that he reportedly confirmed a run for a fourth term as Texas governor and ruled out a 2028 presidential bid. Even if he later reversed course, he would face a crowded GOP field where figures like JD Vance and Marco Rubio are receiving more attention in early polling and straw polls. The market price of 0.85% is already very low, and while my estimate is lower, the absolute edge is small and the market is long-dated, so no_trade is preferable.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.003,
  "market_probability": 0.0085,
  "edge": -0.0055,
  "confidence": 0.66,
  "reasoning": "Abbott's probability of winning the 2028 presidential election appears extremely low. The strongest evidence is that he reportedly confirmed a run for a fourth term as Texas governor and ruled out a 2028 presidential bid. Even if he later reversed course, he would face a crowded GOP field where figures like JD Vance and Marco Rubio are receiving more attention in early polling and straw polls. The market price of 0.85% is already very low, and while my estimate is lower, the absolute edge is small and the market is long-dated, so no_trade is preferable.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Inside the RNC: If Abbott is going to run for president in 2028, it starts now.",
      "url": "https://news.google.com/rss/articles/CBMikgFBVV95cUxNeFh4ZWRpYUg5M2RtcTZrd1F3NVZvekQzeHRtWnUwcmFOOWxQNVQ1ME4xcGZycTFLdzRPMHpuN09kZHdfeVBCYjZudElseTJwb05XRGVlSTNiTWl3c2FMendKQk9hZ1JDU3FXZ2o1cl8xVkJZaklSVDVLMk5MZmVVeER2YTJKc01vWEg2eEFrSkNrZw?oc=5",
      "summary": "Discusses the possibility that Abbott could position himself for a 2028 presidential run, suggesting he has at least been viewed as a potential national contender."
    },
    {
      "source": "news",
      "title": "If Greg Abbott is going to run for president in 2028, it starts now. What's at stake at the RNC",
      "url": "https://news.google.com/rss/articles/CBMingFBVV95cUxNdy1URllQdEZBTm9tRWZNUzZDSjVUZDJGcnUwUXlNdlIxVER4ME1hYWlxTFp5dUdrVUpSZ0NiYTR3NG9ZbE5nNEhlUEFQbXduVEVIbnMxa1JYSkVqbXRjdWNJOXFzRHN6Q25tTThwMjRFUEI3RU5yYWhrd0pyX01VdkZfeHVTWVZYS1NhdWhoZFNwQmFJYzQ0NGdIMUczUQ?oc=5",
      "summary": "Frames Abbott's RNC presence as potentially relevant to a 2028 presidential effort, though speculative."
    },
    {
      "source": "news",
      "title": "Greg Abbott and Gavin Newsom are both appearing in Houston this weekend",
      "url": "https://...
```

## 55. Will Trump acquire Greenland before 2027?

- Top market ID: `997488`
- Condition ID: `0xd595eb9b81885ff018738300c79047e3ec89e87294424f57a29a7fa9162bf116`
- YES/NO price: `0.0535` / `0.9465`
- Duration: `72918 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/8d20c34b-bb93-4bf3-a720-0f0ef6cbe6f6.json`

### Market Selection
- Selected ID: `997488`
- Selected condition: `0xd595eb9b81885ff018738300c79047e3ec89e87294424f57a29a7fa9162bf116`
- Selected question: Will Trump acquire Greenland before 2027?
- Matches top market: `true`

### Search Plan
- Keywords: `Trump, Greenland, acquire Greenland, US purchase Greenland, before 2027, 2027`
- Queries:
  - Trump acquire Greenland before 2027 prediction market
  - Will Trump buy Greenland before 2027
  - US purchase Greenland Trump 2027
  - Trump Greenland acquisition prediction
  - Polymarket Trump Greenland before 2027

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Trump acquire Greenland before 2027 prediction market | 10 | 15 | news:ok(15), reddit:ok(0) |
| Will Trump buy Greenland before 2027 | 10 | 20 | news:ok(15), reddit:ok(6) |
| US purchase Greenland Trump 2027 | 10 | 20 | news:ok(15), reddit:ok(7) |
| Trump Greenland acquisition prediction | 10 | 16 | news:ok(15), reddit:ok(1) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | US Greenland Acquisition Odds: Top Prediction Market Value Plays - Covers.com | https://news.google.com/rss/articles/CBMigAFBVV95cUxNUXV4S0RxbXp5Ml9RSms3Q2FXN2RWYzgzTXE4SVhXQWdmSHZVQ2J3ckpmeHZMbkFKZHNSMGdGUWVLc0lLeTI5SXl3Rk9NM3JzdDQ4V0t2Qnh1YXRsOUI3YVNWMEZfMkdnVXVDbEZobWwzaVRveFlCc0hoRWxZWkxfTg?oc=5 |
| news | Trump To Secure Control Of Greenland In 2026? Nah, Say Crypto Punters As Rhetoric Cools Significantly Sin - Benzinga | https://news.google.com/rss/articles/CBMi8AFBVV95cUxQQ0FOaGE1VExfZzhxNUNWQURaV25RaC11dkU4MjBOZDA0VFlkbnRZTnVURi1KS0JzSzAydjhWWEp3Q1kzMlMteC1Pc0dyNnp3R0NydldEWEx3YmVKeGt3SGhkNkVfTERHMGl6T2gwUFlXMlNXUnBEVzhNLXJIcmRRQkZuLWpuSjJ2amhDOG1iMWNiYU1MMFZCSy04Wk1OS3M0MnNWZlJWVGdsNFlweURDQS1QOF9TV2ZGN3EyUU9Ua2ctcTdiZE5XWDFSMURobHJqWF9nRVFhSExWTFB2aDBmTDc1d2hBRWVuemNnelk2bFU?oc=5 |
| news | Kalshi traders see a 42% chance of a Greenland deal before Trump’s term ends - Fox Business | https://news.google.com/rss/articles/CBMipwFBVV95cUxNdktzejdCbWlRQWtvQnJIcUhkUkZjSzhpcWk0WlRZaVpsQmgta1dTc09RdjRabGE3UldCSS1oSjA3LVJVZkozcmhZcnFqQ0NjeGQxcmk2VnlSdGdldVA5TWlfVGpuTVJMRHYzbDFXekNTaDNKaGNJdldRTkVNQzA3TEpuWUtpNE90NU8xM2xkQlJKS2s5UF9rMGNVQ2dsRlRfaDBlYnc3MNIBrAFBVV95cUxOdUVDWDFvaExhcXVjZlZJNUplajhTcnFaZE5ueFZ0QnA3UXVkc1J1dzVmU2tiZ0M4Q2U2NnlhUFJQMm8yREs2Q0loQ1BTb3ltSmpkZGpXX0ZGYzdGUzJNeFZ2aC1jZVd4NHQ5R0hKSVRPYWN0SzJybTlmb2ZYRU1CSzBkUk1kWjFXaGZfdHJNYWZRMGJLUkVMd1BjVjY0SktxWEhoYjAweFVYc3FY?oc=5 |
| news | Will Trump Take Control Of Greenland? Here's What Bettors On Prediction Markets Think - Stocktwits | https://news.google.com/rss/articles/CBMiwAFBVV95cUxQRjhUdHd3b1VpS3MzTzFUek1rd1dpcDc1MzMzN1U5Rm9Rekp1UDh3aS1STHEtWV9nYmFsYlNWRXdQTzJGMGNDQkVreDNfclVUMTA2ZElEUTNRcEpsVHAwVTNneWVFYl9wajByOHE0S2lzM2RsWFIzOWw1emJsdmtIaDVseDZ4MXYwcUVVM2FFM0xIT015NzdzbmZPdlFIMGgzY3JNcmZqYlZpb000UHdHajBRY3RzMkxYd01UZ0NaU0g?oc=5 |
| news | Greenland Territory Bets During Trump's Term - StartupHub.ai | https://news.google.com/rss/articles/CBMipAFBVV95cUxPUlhRcDRSWDAtVlJwWklfZmZNb29WblNocmxuZy0zWUlGX1l6eFp3dlBPbFlmcmhFeWJzMmpBOGxsYldrQzZubHVaX1JhTG1IblFYZ3Vpb3FFdEE2S0RFWW1sQjBmaDZmODFHcGlrdktkaTVJSzdia0N2VHlGQ2FoWVZwcE9uR3M5U0xpSU55dDFjako5RXZINmU3OFpqVXIxekttQw?oc=5 |

### LLM Decision
- Action: `BuyNo`
- Probability YES: `0.0150`
- Confidence: `0.7200`
- Edge: `0.0385`
- Reasoning: The market appears overpriced for YES. Acquiring Greenland before 2027 would require an extraordinary diplomatic agreement with Denmark and Greenland, likely formal US legal action, and major political consent that is not evident. The evidence shows Trump rhetoric and speculative betting activity, but also that rhetoric has cooled and related private-sector Greenland activity does not amount to territorial acquisition. With less than a year remaining before 2027, the probability of a completed acquisition or control transfer is very low.

LLM raw output excerpt:

```json
{
  "action": "buy_no",
  "probability": 0.015,
  "market_probability": 0.0535,
  "edge": -0.0385,
  "confidence": 0.72,
  "reasoning": "The market appears overpriced for YES. Acquiring Greenland before 2027 would require an extraordinary diplomatic agreement with Denmark and Greenland, likely formal US legal action, and major political consent that is not evident. The evidence shows Trump rhetoric and speculative betting activity, but also that rhetoric has cooled and related private-sector Greenland activity does not amount to territorial acquisition. With less than a year remaining before 2027, the probability of a completed acquisition or control transfer is very low.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Trump To Secure Control Of Greenland In 2026? Nah, Say Crypto Punters As Rhetoric Cools Significantly Since January",
      "url": "https://news.google.com/rss/articles/CBMiogFBVV95cUxNUE0tYmtfRXpkaGZhS0FndUNxLWQyNUREeUJka0ZUTWJ6N2Z5ZW15bk1sOE1IZkxmNzVJQ0Z0azRhbFVVNk1rbHZYcWVQUGc2MVBOWnJtaXpxeU9ITXg3WWdjN1lzdEpmZzEybkU4bGo5OXhjLWlPQ2hhWTNSVkJycXYwaXdYMDFObWxwTVE3MDRlWjhjSktsdzBiSXlscGxtLUE?oc=5",
      "summary": "Reports that prediction-market odds have fallen as Trump-related Greenland rhetoric has cooled, suggesting declining momentum toward an actual acquisition."
    },
    {
      "source": "news",
      "title": "Trump says he’ll ‘acquire’ Greenland. Here’s what the Constitution says",
      "url": "https://news.google.com/rss/articles/CBMif0FVX3lxTE5iNlRFSks0SWpyUy1OeDRCNU9fYXhxakoxSjZ0NmFPVEhLcENzZV9mR2Jhb1k1RUZ6QXlJM2NnN2ZKalUtYklkSERfRzJtMzM0YlJscXJvTG1UeHpwckp2LW1EUzBjUEUxNlhyeEJjam5OWnpkcmNkTzl2UkNXYU0?oc=5",
      "summary": "CNN discusses the constitutional and legal process for territorial acquisition, implying that any real acquisition would require formal legal mechanisms rather than unilateral presidential rhetoric."
    },
    {
      "source": "news",
      "title": "Trump’s Greenland acquisition bid fac...
```

## 56. Will Barack Obama win the 2028 Democratic presidential nomination?

- Top market ID: `559676`
- Condition ID: `0x88d67705780a3d922317ecb0c78a947a306174d0510df2ae89394d5abfb28206`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `60396 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/ceeeab12-7e73-42d7-9ed8-e721dc46df03.json`

### Market Selection
- Selected ID: `559676`
- Selected condition: `0x88d67705780a3d922317ecb0c78a947a306174d0510df2ae89394d5abfb28206`
- Selected question: Will Barack Obama win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Barack Obama, 2028 Democratic presidential nomination, 2028 Democratic primaries, Democratic nominee 2028, Obama eligibility 2028`
- Queries:
  - Barack Obama 2028 Democratic presidential nomination
  - 2028 Democratic presidential nominee Barack Obama
  - Will Barack Obama run in 2028 Democratic primary
  - Barack Obama eligibility 2028 president
  - prediction market Obama 2028 Democratic nomination

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Barack Obama 2028 Democratic presidential nomination | 10 | 25 | news:ok(15), reddit:ok(20) |
| 2028 Democratic presidential nominee Barack Obama | 10 | 22 | news:ok(15), reddit:ok(20) |
| Will Barack Obama run in 2028 Democratic primary | 10 | 23 | news:ok(15), reddit:ok(20) |
| Barack Obama eligibility 2028 president | 10 | 16 | news:ok(15), reddit:ok(1) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | New Poll Shows How Top 2028 Potential Democratic Candidates Have Shifted - Newsweek | https://news.google.com/rss/articles/CBMiqgFBVV95cUxORVE3S3Nxd0JZdHpSSGlXUjZvVXhqLXRyX0VYNXMySEtYVG5iZjVWczROMnNGYTg3a2wtZnBkU1RsNUg5Zlo3ODQxUVh6VFh0SEgwQmJZUVpSUnl3TTZvSVd1QmJtNTQ2bmxkVnZOMVJfLUhWa0FmWTVjQ0J2eHhBbHdEYUdleWliSmJvVkNvSVA2S3dsQ0p3Uzd5SWtxMG9iVmNjb1FsRzFzZw?oc=5 |
| news | Will the Mamdani effect make 2028 the year of the leftwing president? - The Guardian | https://news.google.com/rss/articles/CBMipAFBVV95cUxNU0ZvVFRhNXJHZ2E2ejVjaXpyLXJaSmJNaVVBejZzam16M2N0cGJQSVQyeEdBQ0NoeTBrMzhWNnpjVVUySW1PY0hJWDh4WDFsYVZJVFNrMHE1czZmWDRtZURNUndlamVRc0g4UHlBc0NZdER4dm1JX1NLb2NqcmhhdXJGSDVzT1RkV3VBUVNNT0NNeDFrdmhQTXhDQVVvS0U1Vi1nMg?oc=5 |
| news | Who is the next Barack Obama? Democrats hope to find out in 2028 - The Hill | https://news.google.com/rss/articles/CBMif0FVX3lxTE1TTFZ0TkxmeGs4ak1XTXQwN2d2aXNSdHpXMHpMVDBsalZwYlEyVkdJdkphV2I3QzBqcE4xTWFSSjhpMjl3cXNUQnEwMEhBMENmTTMtc2l3WWdtOU5GU3hTX0xlX0NuUGJIcjEwYWt5LVFoc015WlBETnBZVVgyeUHSAYQBQVVfeXFMTnNRa0NodmgwX2pzX0xZWFNqck8yUGpkeHpBN3U5RUF5R2JxdnpWYVE5SWJjdzY1VVh0OU1WamVSNnQ4N19fQ19sOXZHNUJrYU5fQzVYdE9FeVE3cV9mbmwwT2w0TlMycTBoTGpzQjJ2dURpR3V2N1VkRWV1OFNJLTNtU0FY?oc=5 |
| news | Democrats Brace for Their Gnarliest Presidential Primary in Decades - News of the United States - NOTUS | https://news.google.com/rss/articles/CBMiiAFBVV95cUxOOXlJRE50NzN4RTAxNFJpX1lFR3FxcGNhRWxjTm84a2xSVzI1em5XaV9fQmtMOUdrMlR5V1RINUh3YXl2b0ZZTThiOWRLbjg1TkEwWDQ1eWgzNTRtQllxLWkxd0JqUHZ2QV9IcUNsTzJ2OVp0ZC1vWVZrMDVuTVp1LS1HSWk4MDEz?oc=5 |
| reddit | CentennialElections' 2028 Democratic Candidate Tier List (As of May 2025) | https://www.reddit.com/r/thespinroom/comments/1kice8q/centennialelections_2028_democratic_candidate/ |

### LLM Decision
- Action: `BuyNo`
- Probability YES: `0.0005`
- Confidence: `0.9300`
- Edge: `0.0070`
- Reasoning: Barack Obama is constitutionally barred from being elected president again after serving two elected terms, making a serious 2028 Democratic nomination effectively impossible. While some speculative articles and polls discuss hypothetical Obama-vs-Trump matchups, these appear to be driven by novelty or rumors rather than a viable candidacy. The Democratic field is instead being discussed around eligible figures such as Gavin Newsom, Jon Ossoff, Wes Moore, Kamala Harris, and others. The market price of 0.75% is still above a realistic probability for an ineligible former two-term president winning the nomination.

LLM raw output excerpt:

```json
{
  "action": "buy_no",
  "probability": 0.0005,
  "market_probability": 0.0075,
  "edge": -0.007,
  "confidence": 0.93,
  "reasoning": "Barack Obama is constitutionally barred from being elected president again after serving two elected terms, making a serious 2028 Democratic nomination effectively impossible. While some speculative articles and polls discuss hypothetical Obama-vs-Trump matchups, these appear to be driven by novelty or rumors rather than a viable candidacy. The Democratic field is instead being discussed around eligible figures such as Gavin Newsom, Jon Ossoff, Wes Moore, Kamala Harris, and others. The market price of 0.75% is still above a realistic probability for an ineligible former two-term president winning the nomination.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Why Obama Barred From 2028 Presidential Run As Cryptic Post Sparks Rumors - Newsweek",
      "url": "https://news.google.com/rss/articles/CBMimwFBVV95cUxQUDQyX0JEbkR5TXhXRjJIMGpxQVN0bmhrME5rVko0eHg1cWlIdFBwSVluRzQtNjVObVlZUWVoNmtLak5fLTJwLWExcHhtejYzZ2RldkFOMkJEMklfeEVUWFlyNHRuMjJDemxOeFJlVDY4dmRkaEZ4QVFDVHMzaG45LWVHUlpiVTRFeU16TEpEWlFYeUhDUFhDZlZrVQ?oc=5",
      "summary": "Explicitly notes that Obama is barred from a 2028 presidential run, undercutting the core premise of him winning the Democratic nomination."
    },
    {
      "source": "news",
      "title": "2028 Democratic Presidential Primary: Latest Polls - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMijwFBVV95cUxPSUg2TUVZbERhNXlwUVNleEdVNkg5Q1ZLeGlCdzFtREVyYk5LNTF1b3QyNmFkZ1hRVGttMWM0SGczeXFLRU5OMWFNZHU2eXNtdml4NzRza2Vtd1Q4YWw0aUlvOWdOdTJoalhyWmpPNm1ZOEhaRnVtaGlWclo2U3NleWxBVjJNY29ocHB5ZTJfWQ?oc=5",
      "summary": "Coverage of the 2028 Democratic primary focuses on actual potential candidates rather than Obama as a viable nominee."
    },
    {
      "source": "news",
      "title": "Newsom embraces Biden in run-up to 2028 primary - Axios",
      "url": "htt...
```

## 57. Will Stephen Smith win the 2028 US Presidential Election?

- Top market ID: `561240`
- Condition ID: `0x66b906b8205f48a26beb8e553bbb1e7954e87e4f6e1d539823441221d1806e8f`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `79644 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/dcd03c41-335b-4b05-8ce8-bc8d8f0c40c7.json`

### Market Selection
- Selected ID: `561240`
- Selected condition: `0x66b906b8205f48a26beb8e553bbb1e7954e87e4f6e1d539823441221d1806e8f`
- Selected question: Will Stephen Smith win the 2028 US Presidential Election?
- Matches top market: `true`

### Search Plan
- Keywords: `Stephen Smith, 2028 US Presidential Election, 2028 presidential election, US president 2028, Stephen Smith 2028 campaign`
- Queries:
  - Stephen Smith 2028 US Presidential Election
  - Stephen Smith presidential campaign 2028
  - Stephen Smith running for president 2028
  - 2028 US Presidential Election candidates Stephen Smith
  - Stephen Smith election odds 2028

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Stephen Smith 2028 US Presidential Election | 10 | 20 | news:ok(15), reddit:ok(6) |
| Stephen Smith presidential campaign 2028 | 10 | 22 | news:ok(15), reddit:ok(9) |
| Stephen Smith running for president 2028 | 10 | 25 | news:ok(15), reddit:ok(14) |
| 2028 US Presidential Election candidates Stephen Smith | 10 | 18 | news:ok(15), reddit:ok(3) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Stephen A. Smith Hints At Plans For 2028 Presidential Election - Yahoo | https://news.google.com/rss/articles/CBMiogFBVV95cUxNVGlVRHJjZXVGa3FwU204QzFpeHRzend4WWY1a0g1OFpXbkEzOWxQaHRmZVBNbGJYbWlGN3ZUeXRpX2ZPanRqQVlMMVFQdmRxa01aVjMybWtmU0x2S1BLS2pCb0IzWWY2aGFPN2pEZmpqTGNpUGVXOFcxQ0k3TDEtYjNQc2xOam9xd3ZONkdhQnJWVWRhb3BDckFObWZQdUdkZ0E?oc=5 |
| news | Stephen A. Smith warns ‘not a damn soul’ can beat Vance-Rubio ticket in 2028 presidential election - Fox News | https://news.google.com/rss/articles/CBMitwFBVV95cUxQaHlYSlRYTjgtTEo0cFFWYkdsRXVHRml5LXlzUUVmLUxXZzBwY2FQMHRxdjhmcE1vdm9FVC1RUUJfVjB4MXU4TmxBdWFmREI2Ui1CeFFWbmZ0dXlwQ2k1VVM4NE91WERDaXhSVkYwcWtkN1RCTnYtaU8xYjV3aERReHJoVVZiZGFIeGQ3R042UF9jUVRkMmxmVEJta0s2Q1pfaWZxdG9xb3lXeW83czcwNXVmYmtORkHSAbwBQVVfeXFMUFN1dGRnczQ5M2diVHZYa1Qyd19laEZaQ2dGSnNOU2M2cWhWa0dTQTFIVW9qdTl2TkpJWElIeEsxUXZBMkZTRlhBOWNYTERYOS1UNmZDVWlkQlRvUHp1MTRoU2ZfWE9tMkEycDAzbDAtbzJ0WFNOUDFGWnl4dER2bVZSMmpPYVhNYWNDejFjaDh3OUNhbFFnRi10ZFNuRnJaU1ZURlpvTjJ0TEQwMkRjb21wSk9Lbl9hc0Zqd2E?oc=5 |
| news | Stephen A. Smith shuts down 2028 presidential run rumors with surprising reason - MARCA | https://news.google.com/rss/articles/CBMiqAFBVV95cUxPbFZRZVJhMW45UTVscHlLRmdPWW93S3czOXVCR3poTlhKRVduOXotU3VYa2pzbi1nbkZNOGtKekp4UDNZSkk3cE5sS3BULU5vSGhZXzMwMjFTWEh6Y19hY3lpeFc4TWlXeHVULUk1OGZfdHhXZzhwbUZDU2RZNjg5N2sxeE1JMTh0UFVSZE8yMkcycE81bmloUWZZa1JQaUtIOGdxZkZPV2HSAagBQVVfeXFMTzBCTG1ZVWRXRFdrdDlxNDA4VTBoZUZMamtzQjFXRndNOW52MjhTc01pU01PU3ZHWjNYbzc1R01SdjRPaUYxZjlEZi1SZ2djUWhiWVpGQm8wUkFNLU93dFVONURMdnFkR01LTnFPODVYdWNESDV1NHZCMkw1VzVfYTFXS05YWm56QkFIa0JWRXdVTHdJeEcxWlMwTG5WVEl3WVd0d3c3NUNO?oc=5 |
| news | Stephen A. Smith gives surprising answer about potential 2028 US President campaign - hitc.com | https://news.google.com/rss/articles/CBMipwFBVV95cUxOcEF2cnR5R2FSLVc5NUFaLXQ3VXBjcFcwRlZHdGJJbXJKVHlwQ2RTSVEyTkxyUHdUckxOWENzT3psUDM3bE8zWDQ3dUw2Q3J5dkFjRDNDb1N2Q19yUVYyR0pJNkNRM0dFM1BxTHVxVHVSRm8xMlA0ZTdrMy1SRjRyejBWVXJOc0I2LU4yUmZjbENhb2VKbUtKenYtY1lheDZIWktXZmdBMA?oc=5 |
| news | ESPN's Stephen A. Smith Finally Addresses 2028 Presidential Rumors With Sean Hannity - Yahoo News New Zealand | https://news.google.com/rss/articles/CBMihAFBVV95cUxOMExmNnhnZ0JDRjhiUnNjRjZiQkJ1LWNLRUdQMWFuY3lBYmFSWm5NT1BaT19mRktRekRvejZBdVh1WlYwZXBNOXFzd2dwZDhYU2pXWXlRSk4wTXo1MHFoSGt1Z1NHMTZfSlo5VUhiYTRuQkhhbVNkTUh5b1ZQWVM1MjJwM08?oc=5 |

### LLM Decision
- Action: `BuyNo`
- Probability YES: `0.0005`
- Confidence: `0.7200`
- Edge: `0.0070`
- Reasoning: Stephen A. Smith has received media attention for teasing or discussing a 2028 presidential run, but the evidence shows no formal campaign, inconsistent statements, and at least some reports that he has ruled it out or downplayed interest. Even if he ran, a media personality with no elected-office experience would face extremely long odds of winning a major-party nomination and then the presidency. The market price of 0.75% appears too high relative to the plausible path-to-victory probability.

LLM raw output excerpt:

```json
{
  "action": "buy_no",
  "probability": 0.0005,
  "market_probability": 0.0075,
  "edge": -0.007,
  "confidence": 0.72,
  "reasoning": "Stephen A. Smith has received media attention for teasing or discussing a 2028 presidential run, but the evidence shows no formal campaign, inconsistent statements, and at least some reports that he has ruled it out or downplayed interest. Even if he ran, a media personality with no elected-office experience would face extremely long odds of winning a major-party nomination and then the presidency. The market price of 0.75% appears too high relative to the plausible path-to-victory probability.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Stephen A. Smith Wants To Take Part In Presidential Debates As A Democrat - Forbes",
      "url": "https://news.google.com/rss/articles/CBMi0gFBVV95cUxQT2VMdGxzV25meUtuMDFsT0FldUZPYllkTFBMYWl2azQtVXVEZGUzb1NXRDFTeDF2TzlDRFd3cjhhYXRPbFRQTWtqSWQ4bnFpaXYxWVUyN3Bxa3BFdjVsTW9kQmpBOHZuV0JQU2VPYmVnVGUzM3gwTWhOSFRwMTZ2TWFnUXpoU3Q2MGl6V2dDRFVEemQ3b0s0QU5fX05RNUkzVUdfSW1EU05fRm5kaTVyQURsOFJxQ1M3YkVlck5kTVZKV3I2M3BvOEQ0bGNZTmZGX0E?oc=5",
      "summary": "Reports that Smith expressed interest in taking part in Democratic presidential debates, suggesting at least some openness to a political role."
    },
    {
      "source": "news",
      "title": "Stephen A. Smith says he has 'no choice' but to consider a run for president - ABC News",
      "url": "https://news.google.com/rss/articles/CBMiigFBVV95cUxPcWlRdTU3TXJ0bEVPMU42aFl5VUF2aDdwY1I2bE1mbTRYcFFsZWIyM09RRXNRNW9ERjFVN0dhUXdfdVFZakhQdmdHMXBrLVdYcmpJS1g4VHp4QlZWaFBXU3l4UG5rVVFYOGdvcXRMRTA5WUZrUFFiYm1EU2Q2NXYwaGg0dVN2cmJlZGfSAY8BQVVfeXFMTkMwLXN1UkVReXRtYnloX3drQzBjRFBPZEhVckg5MVVsVWViRVpLUlJIbmVQNm5lYTNkTTNfSWc5YkhKMVhPV3pKNVFaZFVzbFdCTFpla0JWTTB3dHEwQUd2WkZQVlpOOXE0RWRlWEllS3BzanExelFDVEtmLWd5NVJGMVRfX19wa3VLOHRwdUE?oc=5",
      "summary": "Smith reportedly said he had 'no choice' but to consider running, indicating the idea h...
```

## 58. Will Tulsi Gabbard win the 2028 US Presidential Election?

- Top market ID: `561242`
- Condition ID: `0x8fc141205ebce5adf437bfdf4d0c5ff58ff24293b79c9431991346c208bb48ed`
- YES/NO price: `0.0085` / `0.9915`
- Duration: `69209 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/9cd6891b-26fb-4fea-99c4-ae0bf55ebb08.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561242`
- Selected condition: `0x8fc141205ebce5adf437bfdf4d0c5ff58ff24293b79c9431991346c208bb48ed`
- Selected question: Will Tulsi Gabbard win the 2028 US Presidential Election?
- Matches top market: `true`

### Search Plan
- Keywords: `Tulsi Gabbard, 2028 US Presidential Election, 2028 presidential winner, US election 2028, Tulsi Gabbard 2028`
- Queries:
  - Tulsi Gabbard 2028 presidential election prediction market
  - Will Tulsi Gabbard win the 2028 US Presidential Election
  - 2028 US presidential election winner market Tulsi Gabbard
  - Tulsi Gabbard 2028 president odds
  - 2028 US presidential election prediction market

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Tulsi Gabbard 2028 presidential election prediction market | 10 | 15 | news:ok(15), reddit:ok(0) |
| Will Tulsi Gabbard win the 2028 US Presidential Election | 10 | 22 | news:ok(15), reddit:ok(7) |
| 2028 US presidential election winner market Tulsi Gabbard | 10 | 15 | news:ok(15), reddit:ok(0) |
| Tulsi Gabbard 2028 president odds | 10 | 15 | news:ok(15), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Presidential Election Winner 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMigwFBVV95cUxPZkxlbXBTTHNoQTNEOE9EVTJGTUtMbTEybmxKUldCLTlLQkg1SmFGZndjQXVGUFRGUzV0SzNydDdmSXBQS09XYXYxUjVSY0JxclBkYkVpTGlLS1N4UEloRlZ4QU1Pd2NLRlFSazl5SlE3MGlZVms3X1hyYUkzalNCX3pLQQ?oc=5 |
| news | Tulsi Gabbard tops Ron DeSantis in GOP presidential prediction market - Florida Politics | https://news.google.com/rss/articles/CBMitAFBVV95cUxOSVB5eGl4aHQ1UTBxQnZtUXBzN2FaaEVxYXVfLUpELTYzbk1GS2xkZWl1cVhQcFRWTWFsTjFHRzRfYlJyQWtyVnFpQkZNbG5MS3NPUEE3V245RDZQbzRlN01rbm5DTE9OaVZidmFSalFqVzJnVFA4UnJHTHd1YzRrOTFTcDl5N2VOajFpb3I5S1RNT2o1ZkZ5dHY5X2JwTmZ6dzVsS2h5cXp2bUVZV2QxcmdMQ0Y?oc=5 |
| news | Betting odds for 2028 presidential election revealed — here’s who the market says is most likely to be our 48th prez - N... | https://news.google.com/rss/articles/CBMilgFBVV95cUxPYjZNdUNCQTRnTTlFSG1FN3hpRWhqdVBrSnBLcjhWRVpwMjAwQ1p4MzEwUUR4LUhJbEhYWHlvUWRYdFM1aFNYVUJ6RjZoNjNseWV0RlpCYW51ZXdsNWJ1dVVRUXlrV3pIM0UwVjI5WENMUDBYSTVxRFY3R3JhTGU0elNJZHBnSVp4RDkwcEdIczBRTHBMUmc?oc=5 |
| news | Prediction markets show major 2028 presidential omen for JD Vance - Yahoo | https://news.google.com/rss/articles/CBMijgFBVV95cUxOVVlOZDZLNTVjbE9wN0JtS2dCaGVyV3FxNHJjUEd0YmR3QlpVNVQ5YjJPQ0JSanhIY0tIODdoTXVfb0xVQVE1RDF1VHJ2bGstNUlZcHM1eFFUbGo0dWZVZE5wbHAyazdXUnlidGZoaldUeWRhZkJwUEFIZ2xHdGpnVHl6XzNtZTIzWVU3RW1n?oc=5 |
| news | Vance, Newsom emerge as top two picks in 2028 US presidential election betting odds - Asbury Park Press | https://news.google.com/rss/articles/CBMizgFBVV95cUxQamc0ZW9BbzdYMGFqVkRjdno5blBHcndoakVQZHBmN1h5MU02OGFOTl9ZNDExYktPeUlKc0hVY19pZV9WdEJjZDh2ODVidTRHM0thUGR6c0JtakdFTXJwOFduN2FOUzlJWnJackNIT1BiVjVQME5RSGxKQkZ4TDM0XzltcTYwVDNmS2R6dnpJMDV4ZXVrakxVOUZZMmNNWWJFUGRTUUVzdjhjZ0VKUXhZR3JEWUhxY2psZDIzUS1zY1FIdFcxX01QZG5UYVJkQQ?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0090`
- Confidence: `0.3500`
- Edge: `0.0005`
- Reasoning: Tulsi Gabbard has some plausible 2028 relevance: she is being discussed in early GOP-leaning 2028 speculation, has not ruled out running, and appears in prediction-market coverage. However, the path to actually winning the presidency is extremely narrow. JD Vance currently dominates early GOP odds and straw polls, broader 2028 lists feature many stronger Republican and Democratic contenders, and Gabbard remains a polarizing figure with reputational liabilities. The market price around 0.85% is broadly consistent with a very low but nonzero chance, leaving no meaningful edge.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.009,
  "market_probability": 0.0085,
  "edge": 0.0005,
  "confidence": 0.35,
  "reasoning": "Tulsi Gabbard has some plausible 2028 relevance: she is being discussed in early GOP-leaning 2028 speculation, has not ruled out running, and appears in prediction-market coverage. However, the path to actually winning the presidency is extremely narrow. JD Vance currently dominates early GOP odds and straw polls, broader 2028 lists feature many stronger Republican and Democratic contenders, and Gabbard remains a polarizing figure with reputational liabilities. The market price around 0.85% is broadly consistent with a very low but nonzero chance, leaving no meaningful edge.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Gabbard won’t rule out 2028 presidential run - The Hill",
      "url": "https://news.google.com/rss/articles/CBMiigFBVV95cUxORjVBZ1pSdXV5MVVENlJVQmw0dHViWGJOX0JOVFlnYlFGQmNiTkEwRTVwenhjN19XSXVFZndSc29qcy0tSlpFMEVfdHRwTS00VWpmN2V3QUZEeEY2eXY5WHZJQk94QU1JMXJmcHpudFhOVkE5cHE3QjQwN2hPUk55N1pLNk5iMmZld2fSAY8BQVVfeXFMT0JCVGg2cWhidksweVNOVG9Bc0V6Y3JjSmxWRFJjVXBidTctSkU4RzEtZkxaUWU3S0NScEpmTUppSk1iRi05ZC0wUnltNkE5X1d4Vnlvc3d2WkxkU0RfbnZ0RnZMVVF1TWxjMDg4NHZuYWtzLVRjR2VJYTZxUkpZSDlMWlp6UEVxZWRqYjVaZEU?oc=5",
      "summary": "Gabbard has not ruled out a 2028 presidential campaign, keeping open a possible path to the market resolving yes."
    },
    {
      "source": "news",
      "title": "Gabbard 2028, anyone? - The Spectator",
      "url": "https://news.google.com/rss/articles/CBMiX0FVX3lxTE9LLWMzQm4xZjFJQVU4MTBDMExCb3B4Q0JsUXF3b0tTVHhFcVBXTHRxMjFjT2k4dWFPZ2NTcFI1aE1VSl9uSnU1U1ctQXR2MHJhZkswc0xnVVdfSThsLUlj?oc=5",
      "summary": "Commentary explicitly raises the possibility of a Gabbard 2028 run, showing she is part of the speculative field."
    },
    {
      "source": "news",
      "title": "Tulsi Gabbard tops Ron DeSantis in GOP presidential prediction market - Florida Politics",
      "...
```

## 59. Will Tom Brady win the 2028 Republican presidential nomination?

- Top market ID: `561999`
- Condition ID: `0xf8dbde8b6e038775a673947e59da2de15a2127272b50b9877400fdbf7cfc3026`
- YES/NO price: `0.0085` / `0.9915`
- Duration: `51358 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/18ba5159-7597-4d75-99f1-f1c1b7bf1e29.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561999`
- Selected condition: `0xf8dbde8b6e038775a673947e59da2de15a2127272b50b9877400fdbf7cfc3026`
- Selected question: Will Tom Brady win the 2028 Republican presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Tom Brady, 2028 Republican presidential nomination, GOP nominee 2028, Republican primaries 2028, 2028 US presidential election`
- Queries:
  - Tom Brady 2028 Republican presidential nomination prediction market
  - Tom Brady GOP nominee 2028 odds
  - 2028 Republican presidential nomination Tom Brady
  - 2028 Republican primary candidates Tom Brady
  - Republican nominee 2028 prediction market

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Tom Brady 2028 Republican presidential nomination prediction market | 9 | 9 | news:ok(9), reddit:ok(0) |
| Tom Brady GOP nominee 2028 odds | 10 | 11 | news:ok(11), reddit:ok(0) |
| 2028 Republican presidential nomination Tom Brady | 10 | 15 | news:ok(15), reddit:ok(0) |
| 2028 Republican primary candidates Tom Brady | 10 | 13 | news:ok(12), reddit:ok(1) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Republican Presidential Nominee 2028 Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxQdUx0eFBhRGhYdWNMbVBQWDlfUnhJbHB3Z0tSY2dmSHlEQU52dWFBRUlTU0dEcnZhMzRwRC1LRm1udUFMQXRfeHdfU19YMXJoN1hNU01SZVB0TzdXRXRYNUhQVlhkbDdXRUg4NVJsNGtCZ0FYb0ZuZ3lhbElPS25CcXJFa1JJd00?oc=5 |
| news | Rubio jumps Vance as most likely to win 2028 presidential race on Kalshi - Colorado Politics | https://news.google.com/rss/articles/CBMiuAFBVV95cUxPQ0VJbWY1UFBBcUI2NnMwbHgzdnJQWmVBZ3JmTnFhbU9pZDRXaFMyckVQZ2czTlNadTRRMkItV2x3NndfQVBYOW11YUhaSm1vd0lMbHZvYnpuY1Bnd3Y1amNyNk9BeWRyZU13dGp3M3lmd3JyeHVFZ0RJTGt5dWRVbWRJYkNSQWFpc0VDZVhYSWVfeHpiNXhIcXltY2RpSlR6aFhwYnNRU183am0xc3VlaF9iVGxJTmNf?oc=5 |
| news | 2028 Republican Nominee Odds for President - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxNSWc4eWU4d3p5UDMyWUtNTlA0eUlIMktvQkJVaE9KaXhCMXZkU29yRzFKc0NhOUstUHhJdDc4aE9USlBLTGhNMUJjNlV5WXBXZWNxT25NTFpVbEZFa1Bydk5XU05hcnQ3ZzZ0Ri1lcW94Uld0VjRZS0F3UTM3WUhMSzRrSQ?oc=5 |
| news | Who will be the Republican nominee for president in 2028? Here’s what gamblers think... - NJ.com | https://news.google.com/rss/articles/CBMiwAFBVV95cUxPYmd1RlR3Yl9ReUUxbS1hQnJvb05HT1RuX3p5RldRZjRIWW9VOWVjS2diZnVDZWNGMmU5dUlJUkplek1TckNEUy1ma1dqZ21jaG9relFnLXhSRy1nbF8yRWxIeGFrazZ0OVR5eFI1M1VzUHBpTFI0V1Ruc1FRY1FYNU5IbXVnSzRyOXdxSmVrVlNzdGpBYmZRYWttY2E2X21HSnhVT1c2RVBaeS1ycFgzVElPbE1RQUJ6ZXMxQ0lXRjPSAdQBQVVfeXFMTThpMkZ4N2h5MFp4WllkWUtYMTdSV3ZPR3BGdjQyLWp5ZmJmWWI0OElnMTZiUnc4YmxraG5Kc2k0clJTQ3pBTTZJdjJ4NTVid3NwTEEtZmZNNWN0TXlNSnVhTXRLVXhYcy1MTGRQZTBEUXRtcUZSZllxdExYa2dMRTNQSTdZODhaYWdJWm84aFppdmVBZW5TXzhiV2hGQXZmLU9vZlpXOHh0am95bi1YT1Q3TzI1MGIwTkxWdUdlUXdHOVpCVXJOMXE0a1ZWR1oxcm1OeUM?oc=5 |
| news | Marco Rubio has now surpassed JD Vance as the favorite to win the 2028 Presidency - Irish Star | https://news.google.com/rss/articles/CBMigwFBVV95cUxQb0c0WnJiRFgtUDNZOFhZYi1pZVNULXBWc1NMWlA0Yi1CX2ZPX2dIbG1KT0RRR19VTkRsYVJ4QjVWNXA5YTBtNmlJVFk3bThWWlBqWUE0aFZOdkYwVVR2OXlrVHNwTU9aS1ZsamZ2aWsxSDlrenNId1FYN1ZTV0czVi1xQdIBiAFBVV95cUxOVklwY0ptQVctc2o5UEY0ZDZfUllVdm42cGtvd0hyOFZka0RMVnlPU0MxOEJDWDVXaWktVkI2X1hUbVdVX0ZkeEFfX2FkTFZCckJ6LTNmeXprV1JvZFctR09RSjlsbks2YlpfbHoxeERkQmpJMWY2RDZCSUl3N2dhSlU2bGRVc3Y0?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0015`
- Confidence: `0.5500`
- Edge: `-0.0070`
- Reasoning: There is no meaningful evidence that Tom Brady is preparing a 2028 Republican presidential campaign or that he has support among GOP voters, donors, activists, or bettors. Current reporting and markets focus on figures such as Marco Rubio, JD Vance, Donald Trump Jr., Ron DeSantis, and Tucker Carlson. Brady’s celebrity status gives him a nonzero tail path, but winning a major-party nomination without visible political activity is extremely unlikely. The market price appears high versus fundamentals, but because this is a very low-probability, long-duration market with weak direct evidence, no_trade is preferred over buy_no.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.0015,
  "market_probability": 0.0085,
  "edge": -0.007,
  "confidence": 0.55,
  "reasoning": "There is no meaningful evidence that Tom Brady is preparing a 2028 Republican presidential campaign or that he has support among GOP voters, donors, activists, or bettors. Current reporting and markets focus on figures such as Marco Rubio, JD Vance, Donald Trump Jr., Ron DeSantis, and Tucker Carlson. Brady’s celebrity status gives him a nonzero tail path, but winning a major-party nomination without visible political activity is extremely unlikely. The market price appears high versus fundamentals, but because this is a very low-probability, long-duration market with weak direct evidence, no_trade is preferred over buy_no.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Bettors put Tucker Carlson over Ron DeSantis in 2028 GOP sweepstakes",
      "url": "https://news.google.com/rss/articles/CBMifEFVX3lxTFBJZ2xmbW1JbVZ1RnZCel9MRGRxY0pUdmNBSV94TU5WUTdmbFNDMkdLTk5Zd0pZQmhkS0h5Z0ZhTW1PZWl4SGtzX1Q4UWM4RXJTMmhBWkdnMTdyZFd6Y0VqLV9RMDRyd202djd5NWMxa0pmX2FzaUdzWHFoc0U?oc=5",
      "summary": "Shows some market openness to nontraditional media or celebrity-adjacent Republican figures, which gives an outsider like Brady a very small theoretical path."
    }
  ],
  "opposing_evidence": [
    {
      "source": "news",
      "title": "Vance, Trump Jr. early favorites to win GOP nod for next president: Poll",
      "url": "https://news.google.com/rss/articles/CBMi3wFBVV95cUxOQzRMZ2haSzRESUFDUUZKdkEybEV4TVJFMFlJV2g4Z1RoVjVJeHVqejR0NzNYdjQ4M0ZqVTA0bXVqQ3NCR0VXQkRKQV81cW1PRzQ1TnNCdHZrbXhoU2VJTEN4WFhKODhlZXJUZXVOY3JrWVU4NnVWOVVodmNSaHVSRHdfVE50TEdVYVZYUVl3ajcxVTdYb3JmR28wMnNCeHIxY0RDZ1JldzRRc2hUWXZkVmZMN1BMWXB2X2ZTWlFFamZJX1IyVW5WWkZDMTctWURqWHNwLTlETG5SZngyUVZV?oc=5",
      "summary": "Polling identifies JD Vance and Donald Trump Jr. as early GOP favorites, not Tom Brady."
    },
    {
      "source": "news",
      "title...
```

## 60. Will Richard Grenell be the leader of Venezuela end of 2026?

- Top market ID: `1105754`
- Condition ID: `0x831493dce463d9adcad78c492f2cbec6ecdac31f4e8c5a894fdac68c130549d4`
- YES/NO price: `0.0015` / `0.9985`
- Duration: `94070 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/f5460e09-0ee0-42e3-bfcc-e859c04cf59f.json`

### Market Selection
- Selected ID: `1105754`
- Selected condition: `0x831493dce463d9adcad78c492f2cbec6ecdac31f4e8c5a894fdac68c130549d4`
- Selected question: Will Richard Grenell be the leader of Venezuela end of 2026?
- Matches top market: `true`

### Search Plan
- Keywords: `Richard Grenell, Venezuela leader, Venezuela president, end of 2026, Venezuelan government, Nicolás Maduro, Venezuela political transition`
- Queries:
  - Richard Grenell Venezuela leader 2026
  - Will Richard Grenell become president of Venezuela
  - Richard Grenell Venezuela government role
  - Venezuela president end of 2026 prediction market
  - Nicolás Maduro Venezuela leadership 2026

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Richard Grenell Venezuela leader 2026 | 10 | 15 | news:ok(15), reddit:ok(0) |
| Will Richard Grenell become president of Venezuela | 10 | 19 | news:ok(15), reddit:ok(4) |
| Richard Grenell Venezuela government role | 10 | 15 | news:ok(15), reddit:timed_out(0) |
| Venezuela president end of 2026 prediction market | 10 | 19 | news:ok(15), reddit:ok(5) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Trump has a list of demands for Venezuela’s new leader - Politico | https://news.google.com/rss/articles/CBMihwFBVV95cUxNckJ6WmNiNTlfOGx1Qi15YlZidTFxRGhXUFRUSlBvZVc3MDI1NnpoaXVNU1Rlb3hWa19tU2x5M1pSU25lcl96NVFEb25CS1RoeGlBd0dKaFFZdW9XTTl0VjhXRnY0VEh4Z3cyZ2hIdk1Jd1ZIUjhaMWhwdVlGWDh4ZEMtSlhiSjA?oc=5 |
| news | Trump announces Ric Grenell departure as Kennedy Center head - The Guardian | https://news.google.com/rss/articles/CBMihwFBVV95cUxPdFVzU0JRUEVSOU5RejVmUjY0c1A5cS1FN1I1Znl2NndUM1lyTGpFV3VXZkVmNUpaTlI3R0Fsd3hKUGluQnBPUG1SZ1JwdkdCUzJfdEpwZ05oUWR1Z2pxZWRyclpmRk5Wbk5OQ0FfUDdLRkpZMWNVcS1RTXUzZ1FIOGR0VDN0bGc?oc=5 |
| news | How a Battle Inside Trump’s Team Could Decide Venezuela’s Fate - Inkstick Media | https://news.google.com/rss/articles/CBMikAFBVV95cUxNMVNJVEFWTTR5am1iR3p1TXZ6UmVNdTNNRk9fYmQxOVZSVE5MbkM2MnFFcDZQX1ozZWgtM3RiYzFTLXhSbmdQY0pFLWU2aThBbTU3dGlESVFCb2xWR0Y3UnltMkxtYVF2NXBCa21iV1Y4OUhZRldnMjJUSnRCSnZNcUJEY0Z1MWVnb3UzakktUWk?oc=5 |
| news | US Energy Secretary Chris Wright touts oil production on Venezuela visit - Al Jazeera | https://news.google.com/rss/articles/CBMiswFBVV95cUxPanlZNW1OODFCZWRrS1pQeTBseVlFTDEtUWpRX0I0bS1lTGtERktDTXNleC1jcVM4NEhMNGxfNThlQVNXb1ZxRF9FYXljTWxlNWZMTF8xV1RnWDRJS0U2ejBkVDlWSnFRVHZ2QU9tVDBsMW5IYXAzTllyVTFQSzFRQnRGUG9zZkNEX0p6WlZSSzRzSm1CMVVMb09ybTR6OU03cldrX2RJX0N5cUpYOEVUYmxrTdIBuAFBVV95cUxPNlhPRWxiU0szMDlreFB6emJNdVJHaHdSQl8zZmFwMVA3ZzJMaV9uT0FqNWRHYXYzX3poRVd3RVNKblI2cUlYVTA0Sy1HaFc3VUYwdzZzTWxtb3p3VU1vdEliNjFPUGJfUDNqY3VRTjBHVldiRGtJYXVPckJPNlFhS1huZXdlQ2p1WXhtRXhkRW1fdlQ5ZzJBLWdiMExSVGJxYU8xR0E5LWotbE9feXJtRm1nS2hWVDJK?oc=5 |
| news | Gay Trump toadie Ric Grenell may soon be on his way out of the White House - LGBTQ Nation | https://news.google.com/rss/articles/CBMiqAFBVV95cUxNekF0dW5OaFdCZGV2R1AwMG16cWVhY0Y2UXhTbzVwcU5yR0dxUm9UWlh4bExGSHdvRUVkMXdVMS0yendpZkgzWTRrWUFfbFFnbVZ1ZGlBNGRRYm1tOFJzdkhGVEVuWUMyYjljVGxxcWxNS2JONl9wQkJGcXZaLWpCZGFLaEplclhOOW1rQVY4YU9BWkg1dmR3T0JRTVNkZVR0STlHSUtGNWw?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0002`
- Confidence: `0.6500`
- Edge: `-0.0013`
- Reasoning: Richard Grenell has been involved in Trump-era Venezuela diplomacy and reportedly has clashed with Rubio over policy, but there is no credible evidence that he could become Venezuela's leader. He is not Venezuelan, lacks a domestic political base, and even a forced regime-change scenario would almost certainly elevate a Venezuelan opposition, military, or transitional figure rather than a U.S. envoy. The market price is already extremely low, and while the true probability appears even lower, the edge is tiny and resolution/fee/liquidity risks make no_trade preferable.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.0002,
  "market_probability": 0.0015,
  "edge": -0.0013,
  "confidence": 0.65,
  "reasoning": "Richard Grenell has been involved in Trump-era Venezuela diplomacy and reportedly has clashed with Rubio over policy, but there is no credible evidence that he could become Venezuela's leader. He is not Venezuelan, lacks a domestic political base, and even a forced regime-change scenario would almost certainly elevate a Venezuelan opposition, military, or transitional figure rather than a U.S. envoy. The market price is already extremely low, and while the true probability appears even lower, the edge is tiny and resolution/fee/liquidity risks make no_trade preferable.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Venezuela frees 6 Americans after meeting between President Maduro and Trump’s envoy",
      "url": "https://news.google.com/rss/articles/CBMimwFBVV95cUxPdnp2ZHBDeDN0REx6NUlqQm5Rbk5jQTFzSXRKNUhHOW5JOU12emdtaE1qaTE2eWhqbExIS24tQTZkby1KZU9PWW12RzlrdEFEaVhiNkx1aDU0ZVZjR19HczdhTnJidlp4X0RWeVNXT1RBSUYzUXRtak1ycWZ4MXY0b0g0T0d4bEFkWEJ3em44YmtwRU0ycjU4ZjVaRQ?oc=5",
      "summary": "Grenell has had direct diplomatic contact with Maduro as a Trump envoy, showing some involvement in Venezuela policy."
    },
    {
      "source": "news",
      "title": "Rubio and Grenell, Trump’s dueling diplomats, clash over Venezuela",
      "url": "https://news.google.com/rss/articles/CBMinwFBVV95cUxNb1V2U1BURjlQejNHMV9NUUlGMVNKbllSb1NPdGswT0R6dnljMlJhWGpoU3pWckNTdUhHaW0tc1Fad3RHS3FpRFdrM0lTWmZwMHkxUjE4Z0kzcXRGY2xpMi1hdk5fZGstTWw2b1FsTzFlNXhKamh5NF9GYUhmT3Y4UXdtSGo0XzBEeHJ5NVg3QXh5X1JkNndCZUt1Rjc1ZnM?oc=5",
      "summary": "Grenell is reportedly one of Trump’s key Venezuela policy actors, creating a remote narrative link to the market."
    },
    {
      "source": "news",
      "title": "Trump has a list of demands for Venezuela’s new leader",
      "url": "https://news.google.com/rss/articles/CBMihwFBVV95cUxNck...
```

## 61. Will Sarah Huckabee Sanders win the 2028 Republican presidential nomination?

- Top market ID: `561982`
- Condition ID: `0x00ad3bb5284b0b2314b1a2d42812fe292f606619c6278bd95c9d905816c240f6`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `74491 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/1d734e99-cf44-4bf4-8a9a-bd0679a18b33.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561982`
- Selected condition: `0x00ad3bb5284b0b2314b1a2d42812fe292f606619c6278bd95c9d905816c240f6`
- Selected question: Will Sarah Huckabee Sanders win the 2028 Republican presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Sarah Huckabee Sanders, 2028 Republican presidential nomination, 2028 GOP nominee, Republican primary 2028, US presidential election 2028`
- Queries:
  - Sarah Huckabee Sanders 2028 Republican presidential nomination
  - Sarah Huckabee Sanders 2028 GOP nominee odds
  - 2028 Republican primary Sarah Huckabee Sanders
  - 2028 Republican presidential nomination candidates
  - prediction market Sarah Huckabee Sanders 2028

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Sarah Huckabee Sanders 2028 Republican presidential nomination | 10 | 18 | news:ok(15), reddit:ok(3) |
| Sarah Huckabee Sanders 2028 GOP nominee odds | 10 | 15 | news:ok(15), reddit:ok(0) |
| 2028 Republican primary Sarah Huckabee Sanders | 10 | 21 | news:ok(15), reddit:ok(8) |
| 2028 Republican presidential nomination candidates | 10 | 40 | news:ok(25), reddit:ok(20) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Analysis \| Ranking the 2028 Republican presidential contenders - The Washington Post | https://news.google.com/rss/articles/CBMiswFBVV95cUxNblp6MTJqekVrb0lJTm1sXzFub2tDR1lEN1dmRTUtLWp3R2VsZnZoOUtEeUVaT1ZSNnlaTUphUG9NU3NoV2tlaHprdGJnWHNoMjFkZ041dGtUM0NJVXJsa01xY2VuZnFrRk5SZTVsU1pBNG5BZnhadUpjUlltallZN2MzMGpwV2ZMRk5RS1pfa1Q3ZGYyei1nRmdmTzlmd2R1YzZINTlOR2V5TjVUUHBUZWJJbw?oc=5 |
| news | Testing political waters, Sarah Huckabee Sanders headlines major GOP event in South Carolina - PBS | https://news.google.com/rss/articles/CBMiyAFBVV95cUxONEpLWlJsa1VsdjZicDdWY1JsWElCVlA5Q05KWHFBSlU5TEJ0RTkteEdxQ2xVaUFEaFpBTkJZSDQydUl1SC1Ud2p0LTZnNnZXLS1TVVhGcVZCTWJ0R1FobzBCdUR3R3dXZGpzX2dBLUpyUWdnM1V2bUVuci1RTkQ5c2Q4M29ETU11Zjd6VGc4S05jdWpMM0RMQ3NyWkhORWxxRkdXa2p4NlJZRjUxTnFvMU1faU0yYnlTUkR2M0RzMGFLWVFrQUhTOdIBzgFBVV95cUxNNkNfMjZmbzg1QzFRWEJrOGNLb2NGRTFnSHJZamdNLWVkZE9sZFpLVzZTZzk1ZnVvOVhKZWh6ZHNic2JtQ1ZKWHkybm4yYUJIMzdlc05ibTZJWEJkT0dsYWNoU040MkJoRXh5WWIzeTBhdDFOdnVIbFVENjRlMUVGWHJaSllDVk93U0hWRmpGWDdQd3lSUndkUzlJakhZN3Y0SDIyQllYbUVMLXhscUsweFJrbGkzWVU3amF5eEx6UjZiSk1nUmlxa3lxNWlWZw?oc=5 |
| news | JD Vance Gets 2028 Polling Boost With Republican Voters - Newsweek | https://news.google.com/rss/articles/CBMihgFBVV95cUxPN1l6MU55SDloc01rT0F4VUZnTko2d0JOdDBfUFBTXzFRc2dRakk4czJ2SFJiZGlnSG1mSG5jWkpvTTRTTExrS2pNU08xQVh0ZEw4eWdhRkZTLWlpQ0dhamdobUdVc0NSQmR4ZlNoVVlaQ3d4czk5ckVvWThPU2pNX1B5Mmhudw?oc=5 |
| news | Gov. Sanders doubles down on Trump, sidesteps 2028 talk - Axios | https://news.google.com/rss/articles/CBMipwFBVV95cUxOeUtmM0Vzek9ud2dPODJhR0FOZE5WV3FMTHI5YURyX1VlZ0t0Zk5IcjBIS2RaX1g4T0Fjc1hJYUZzRUxjSjJsRjlLNzA3dEJ3N0M2Q1ZxVGdHc3NsdC1tLWthaVhNODRzM1diRVJreWlIUENKT3hoWHM3OEh4VGViMzRkMVpXSmZMRDdlbFg1a0dfaXlnRUEtLVdsNndZbXU2cVJ4ZXVkTQ?oc=5 |
| news | 2028 Republican VP nominee - Coinbase | https://news.google.com/rss/articles/CBMicEFVX3lxTE9yVkdZSUxlV29nRHlyLUxUMnUzaW11X2pfSWlydWZIanBXcmtyaFhqRWtxb3o1OU45S3lwUGRFZ0Z6aFZQeFI2ajREQWRXS2JkUjF5clgyN3dQYTFLcXBEeWJzN0phTi1kdC1IZE1hT0M?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0120`
- Confidence: `0.2500`
- Edge: `0.0045`
- Reasoning: Sarah Huckabee Sanders is a plausible but very long-shot 2028 Republican presidential contender. She has national GOP name recognition, strong Trump alignment, executive experience as Arkansas governor, and appears to be doing some early national-party positioning, including a major South Carolina GOP event. However, there is no clear evidence she is preparing a serious presidential campaign, she is not among the main early frontrunners, and the 2028 GOP field is likely to be dominated by figures such as JD Vance, Ron DeSantis, Donald Trump Jr., and other higher-profile contenders. The market price of 0.75% is low, but not obviously too low given the uncertainty and weak direct evidence. Estimated fair probability is slightly higher, around 1.2%, but confidence is low, so no trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.012,
  "market_probability": 0.0075,
  "edge": 0.0045,
  "confidence": 0.25,
  "reasoning": "Sarah Huckabee Sanders is a plausible but very long-shot 2028 Republican presidential contender. She has national GOP name recognition, strong Trump alignment, executive experience as Arkansas governor, and appears to be doing some early national-party positioning, including a major South Carolina GOP event. However, there is no clear evidence she is preparing a serious presidential campaign, she is not among the main early frontrunners, and the 2028 GOP field is likely to be dominated by figures such as JD Vance, Ron DeSantis, Donald Trump Jr., and other higher-profile contenders. The market price of 0.75% is low, but not obviously too low given the uncertainty and weak direct evidence. Estimated fair probability is slightly higher, around 1.2%, but confidence is low, so no trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Testing political waters, Sarah Huckabee Sanders headlines major GOP event in South Carolina",
      "url": "https://news.google.com/rss/articles/CBMiyAFBVV95cUxONEpLWlJsa1VsdjZicDdWY1JsWElCVlA5Q05KWHFBSlU5TEJ0RTkteEdxQ2xVaUFEaFpBTkJZSDQydUl1SC1Ud2p0LTZnNnZXLS1TVVhGcVZCTWJ0R1FobzBCdUR3R3dXZGpzX2dBLUpyUWdnM1V2bUVuci1RTkQ5c2Q4M29ETU11Zjd6VGc4S05jdWpMM0RMQ3NyWkhORWxxRkdXa2p4NlJZRjUxTnFvMU1faU0yYnlTUkR2M0RzMGFLWVFrQUhTOdIBzgFBVV95cUxNNkNfMjZmbzg1QzFRWEJrOGNLb2NGRTFnSHJZamdNLWVkZE9sZFpLVzZTZzk1ZnVvOVhKZWh6ZHNic2JtQ1ZKWHkybm4yYUJIMzdlc05ibTZJWEJkT0dsYWNoU040MkJoRXh5WWIzeTBhdDFOdnVIbFVENjRlMUVGWHJaSllDVk93U0hWRmpGWDdQd3lSUndkUzlJakhZN3Y0SDIyQllYbUVMLXhscUsweFJrbGkzWVU3amF5eEx6UjZiSk1nUmlxa3lxNWlWZw?oc=5",
      "summary": "Sanders headlining a major GOP event in South Carolina suggests she may be building national relationships and testing interest beyond Arkansas."
    },
    {
      "source": "news",
      "title": "Gov. Sanders doubles down on Trump, sidesteps 2028 talk"...
```

## 62. Will Raphael Warnock win the 2028 Democratic presidential nomination?

- Top market ID: `559664`
- Condition ID: `0xdce84960dce38aa4a5800a5eba7c9ac34d2ce49ba9d44c42572c472d468af264`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `78615 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/d74be746-472f-4ce9-8fe1-a800b60a3ca0.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559664`
- Selected condition: `0xdce84960dce38aa4a5800a5eba7c9ac34d2ce49ba9d44c42572c472d468af264`
- Selected question: Will Raphael Warnock win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Raphael Warnock, 2028 Democratic presidential nomination, 2028 Democratic primaries, Democratic nominee 2028, US presidential election 2028`
- Queries:
  - Raphael Warnock 2028 Democratic presidential nomination prediction market
  - 2028 Democratic nominee Raphael Warnock odds
  - 2028 Democratic presidential primary candidates Warnock
  - Will Raphael Warnock run for president in 2028
  - 2028 Democratic nomination prediction markets

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Raphael Warnock 2028 Democratic presidential nomination prediction market | 10 | 15 | news:ok(15), reddit:ok(0) |
| 2028 Democratic nominee Raphael Warnock odds | 10 | 16 | news:ok(15), reddit:ok(1) |
| 2028 Democratic presidential primary candidates Warnock | 10 | 15 | news:ok(15), reddit:timed_out(0) |
| Will Raphael Warnock run for president in 2028 | 10 | 32 | news:ok(15), reddit:ok(20) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| news | A way-too-early look at 2028 Colorado Democratic presidential primary - The Coloradoan | https://news.google.com/rss/articles/CBMirgFBVV95cUxQMkNEcUFCYWpDZnBvWFZ0YjJrbm51Ylg2ZVpvVmk5VWJkbzdPZVA4dWNLdk5tV1NZVjNaRXVwWlViLWVKQ2NlV0ctNG0tTExtMDlhVS1kTTFFb2Q2cW91LWZxbzFsNVZsaGkzTzJ6VEh2SzZSRFF3TTBiZHlwc2lZMFpvdERvX1V3ZEFfb0pidVcwUHc5NWNzd1lhQ091bmFzMG9YaDdwMW1jMEJLM0E?oc=5 |
| news | Sky News Digital Presenter Gabriella Power weighs in on the top contenders to be the Democratic Party’s presidential can... | https://news.google.com/rss/articles/CBMi3wFBVV95cUxPUkRMMkJXQnhwMlAtcHYzRnhHRDRqNDU3M2EtNzJoRGRLTGdqalpQZTN1NUJJb21DcEVXaTAyNlU2cHdLQ3pmekNzeGFaSzdWU1dycFBzb0V3emdlSllNQTlPX0J5NmpwZElTdmlVa1drQ1VrZF9CeFpFU2VkT0Ntel80VGpkQUlnUXEyUkh0OTIzckNCdl9CUElUV2lWWm5DNHdpYXRMandGZzNpNUV5MG5KU0lrT3NnX2I4VmlnbnRxWjVkVFBmT0JfRHRUX0JoQ0xJMFZKX3U5aFRJLTZn?oc=5 |
| news | Opinion \| The 2028 Democratic Presidential Contenders, Ranked by Nate Silver - The New York Times | https://news.google.com/rss/articles/CBMiiwFBVV95cUxPVlJjQzFrbERHZmx1Y1NVQTVHMDhMQ0xtVjc1XzJqZ1VKZDZ5NThtS1JCM204NUhGamJFZERTMERicXBXaXFRZnhKTUMydVVpT1d0Z3NVLWJmSHNfdnpxYlR2T1RHZzJGV1ZEU1p2cVlfT25rTHhDNDFSbk1LeHRpX3JlZEk0cDJocTZv?oc=5 |
| news | 2028 Democratic Presidential Nominee Odds & Predictions - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxONVB6UnBBdFFvbV9OX0dhMER5VHNLa1B5ZHlxdnphY2hEWGtLclU5d1BJTGthVkJDVHBhcktNRWJMcHp2SXFFak1oR2U1UUN4N2Nua1I0X21pVVJ2YlpVcG82QnNmS3VpM1VQc3dnVmtlUmZpY3lHYjZuVG1yQm1hYktsMA?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0120`
- Confidence: `0.2500`
- Edge: `0.0045`
- Reasoning: Warnock has a plausible but very small path: he is a nationally known Democratic senator from a swing state and could fit a post-2024 party-search profile. However, the provided evidence is mostly broad speculation about the 2028 field and does not show concrete signs of a Warnock campaign, donor activity, travel, staffing, or media positioning. The field is likely to be crowded with better-signaled contenders, and Warnock’s Senate seat is also up in 2028, creating an additional constraint. My estimate is slightly above the market price, but the evidence is too weak for a trade.

LLM raw output excerpt:

```json
{"action":"no_trade","probability":0.012,"market_probability":0.0075,"edge":0.0045,"confidence":0.25,"reasoning":"Warnock has a plausible but very small path: he is a nationally known Democratic senator from a swing state and could fit a post-2024 party-search profile. However, the provided evidence is mostly broad speculation about the 2028 field and does not show concrete signs of a Warnock campaign, donor activity, travel, staffing, or media positioning. The field is likely to be crowded with better-signaled contenders, and Warnock’s Senate seat is also up in 2028, creating an additional constraint. My estimate is slightly above the market price, but the evidence is too weak for a trade.","supporting_evidence":[{"source":"news","title":"Who Might Run for President in 2028? The (Very) Long List.","url":"https://news.google.com/rss/articles/CBMijwFBVV95cUxPMmVkZi1DUlctX3Fuc3Z6TktxTnN0b1BIQ0tzODNuVFlVdnJCRE1EeXpVTkZ6QjZKd1NkRnEybmU4X2dQRGFTMUVRRTEzZkNjVWpaamhwZXRUTGJJalhPbjk1aGtuSlJuQ0ROb0FUcTJOYWFOUHRicWlkRURCOWo0ZE1NcWJnUFVmWHkwZ0lhdw?oc=5","summary":"A broad 2028 Democratic field discussion supports the idea that many national Democrats, potentially including Warnock, are being considered at least as speculative possibilities."},{"source":"news","title":"Analysis | Who’s leading the wide-open 2028 Democratic presidential field?","url":"https://news.google.com/rss/articles/CBMirgFBVV95cUxPZHpVMTIyNE84czNfOXFfUkZfMjNaTTlnNzVoU1NCejBvSG1wekpKREZ2QXZSbXVBNlZINHVHMVF3S0ZsVlZSYk1FVkdLTEk2RS1MdTNTRjA1MzhqSUt1cFRHUXhER3B6MmtJcTE5QkVUWmJrYTRGMHBlcHFXQ1JsQlA3NzE4TFRia3dtcF9QNmxpV2xFcm52NWdjdmlaZkkwTHIxTVZLNXZvNl9tLVE?oc=5","summary":"The field is described as wide open, which leaves room for less-obvious candidates such as Warnock to emerge."},{"source":"reddit","title":"Will Raphael Warnock run for president in 2028?","url":"https://www.reddit.com/r/Askpolitics/comments/1i5yj9z/will_raphael_warnock_run_for_president_in_2028/","summary":"Grassroots speculation exists aroun...
```

## 63. Will Roy Cooper win the 2028 Democratic presidential nomination?

- Top market ID: `559672`
- Condition ID: `0x939eeb2dea216749bd409bedde483c3f2bfb0e24d4f2d34461c0b21c6e91f010`
- YES/NO price: `0.0095` / `0.9905`
- Duration: `92769 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/e961d041-03f0-4e2d-9ace-d7352aeab8b7.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559672`
- Selected condition: `0x939eeb2dea216749bd409bedde483c3f2bfb0e24d4f2d34461c0b21c6e91f010`
- Selected question: Will Roy Cooper win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Roy Cooper, 2028 Democratic presidential nomination, 2028 Democratic primaries, Democratic nominee 2028, US presidential election 2028`
- Queries:
  - Roy Cooper 2028 Democratic presidential nomination
  - Roy Cooper 2028 presidential campaign
  - 2028 Democratic nominee prediction market Roy Cooper
  - Democratic presidential primaries 2028 candidates Roy Cooper
  - Roy Cooper odds 2028 Democratic nomination

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Roy Cooper 2028 Democratic presidential nomination | 10 | 20 | news:ok(15), reddit:ok(5) |
| Roy Cooper 2028 presidential campaign | 10 | 31 | news:ok(15), reddit:ok(18) |
| 2028 Democratic nominee prediction market Roy Cooper | 10 | 17 | news:ok(15), reddit:ok(2) |
| Democratic presidential primaries 2028 candidates Roy Cooper | 10 | 25 | news:ok(15), reddit:ok(10) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | North Carolina U.S. Senate Election 2026: Latest Polls - The New York Times | https://news.google.com/rss/articles/CBMilgFBVV95cUxQcG0yWVJ4b1FCblhNSEdUeDZTb1BHUEh2TjItUTN6MjlsV09ZYlA0aHZ4R0V0b2ZjRTA0SHJkTGJxaDJPaXh0OEIxZFhIVWhsd0t2bFBRYTdrc3p1cHZCTmp4UC1UR183S0loRDU2QmE4cGVMZWt4LVA2T05wUHhJQTJ0Q1d3d1M2Q180dWpHTHVFblVaV3c?oc=5 |
| news | 2028 Democratic Presidential Nominee Odds & Predictions - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxONVB6UnBBdFFvbV9OX0dhMER5VHNLa1B5ZHlxdnphY2hEWGtLclU5d1BJTGthVkJDVHBhcktNRWJMcHp2SXFFak1oR2U1UUN4N2Nua1I0X21pVVJ2YlpVcG82QnNmS3VpM1VQc3dnVmtlUmZpY3lHYjZuVG1yQm1hYktsMA?oc=5 |
| news | NC Governor Roy Cooper as Kamala Harris's vice president on Democratic ticket? We asked him - ABC11 News | https://news.google.com/rss/articles/CBMiqgFBVV95cUxNWFVXMlNjTUtNTmJZa1VMUkNpVVZyVHVoMmFfY3VrZ21FWkNYMFRwNnUzSUl2Z2h1Qjg0cnVKc0kzZnZHVUxNNTVXR3R4OEVlN2w3U2lUSHVSX1dNVklkRTZ3VVEtOEQ0alV5cmJmSE81elprYjZVNEdLdlZHRzhoYmlSYmZXQnJMb2lKUU4yMGFybXpCNEpFVjZWVWFvLXg4Z2gyM1RNM29xQdIBrwFBVV95cUxQbWVIYzVPS2JLVFdkeURSdEppWVRzNzMzNU5IbWwzWkpNeVJNa2tOSFB1MkhDeWVtdklGbHdjc3NqOUVQRmVNd0VfZXhnT1MwR2FzNUU5R01yOExfZ0YzU09oQlVlQUVMV054NVJ6N1dNZ0hOcjBIZklQNkpoc0ZqRDFUemVfQjRtQXo3NmFEbldldzc4bTBYSXdFaEQtbzVEZHBvYnRXTFY1WFdoLXJV?oc=5 |
| news | Analysis \| Ranking the 2028 Democratic presidential contenders - The Washington Post | https://news.google.com/rss/articles/CBMiwAFBVV95cUxPT3dqZDNqLUVHb09KV1oxa2J3d1Z4RWRnZjhaVmI0X1RISzhYeGhMRW1kVjI3NzlpemFkeG9sSWRoMUFPT1pHR1gwanFsamJDT09Zb3RuRy1MSkItY1QtajhJUG1MVWg2cHlMQlVlTjdqNjI3OGxaQnpEVVBFRWZfcHJhakljV1ZtT3BGRVQ0b19JVGVOa2dfNGtUbGZOcFl2X2pEZHJfN2dnSGZKakJmdVlCLVNzbldMNzhqUVB0c0E?oc=5 |
| reddit | CentennialElections' 2028 Democratic Candidate Tier List (As of May 2025) | https://www.reddit.com/r/thespinroom/comments/1kice8q/centennialelections_2028_democratic_candidate/ |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0070`
- Confidence: `0.4300`
- Edge: `-0.0025`
- Reasoning: Roy Cooper is a credible Democratic figure: a two-term former governor from a competitive state, previously discussed as a VP possibility, and now receiving attention through a North Carolina Senate run. However, the current evidence points much more strongly toward a 2026 Senate path than a 2028 presidential campaign. If he wins the Senate seat, immediately pivoting to a presidential primary would be unusual and potentially costly. He also has limited national profile compared with likely 2028 contenders such as Kamala Harris, Gavin Newsom, Gretchen Whitmer, Josh Shapiro, Pete Buttigieg, Wes Moore, AOC, and others. At age 71 in 2028, he would not obviously fit a generational-change narrative. The market price below 1% is reasonable; my estimate is slightly lower, but the edge is too small and evidence too weak for a trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.007,
  "market_probability": 0.0095,
  "edge": -0.0025,
  "confidence": 0.43,
  "reasoning": "Roy Cooper is a credible Democratic figure: a two-term former governor from a competitive state, previously discussed as a VP possibility, and now receiving attention through a North Carolina Senate run. However, the current evidence points much more strongly toward a 2026 Senate path than a 2028 presidential campaign. If he wins the Senate seat, immediately pivoting to a presidential primary would be unusual and potentially costly. He also has limited national profile compared with likely 2028 contenders such as Kamala Harris, Gavin Newsom, Gretchen Whitmer, Josh Shapiro, Pete Buttigieg, Wes Moore, AOC, and others. At age 71 in 2028, he would not obviously fit a generational-change narrative. The market price below 1% is reasonable; my estimate is slightly lower, but the edge is too small and evidence too weak for a trade.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Democracy Watch: Roy Cooper’s entry into U.S. Senate race raises Democratic Party spirits and its hopes of reversing MAGA dominance",
      "url": "https://news.google.com/rss/articles/CBMi7gFBVV95cUxOUWpKaE56MGJEWU9vZkQyNHEyRU5mVVFEeWhvTnVzTmhMUFBUalQwOWR3WERabjNZMGw5SXkzWC03VWNjY0tOMXhLUUJoZFF5Ti1VaUkwcUlzSENVOFZjTTZjcFFBbThQOU1LbDJXN0VJb09GYlJIZzFwTGZkaG5UZzFrUGVxRTZYdmt1bXl0d3BwcFpudVdwbXJ3RG9BWDRIMHNKN1JnVHJaQWlEX1hzUWlPNGRKbXRVSGJwRGN0MHdvejR1djNZc1BkdnFJaEdtb1gyeG1fQnh2RlJvOGJjWk1qV0h3Z1lkbEJGQlN3?oc=5",
      "summary": "Cooper’s Senate entry is portrayed as energizing Democrats, reinforcing that he remains a respected figure with electoral credibility in a swing state."
    },
    {
      "source": "news",
      "title": "Roy Cooper launches North Carolina Senate bid, Rubio says Vance would be great nominee in 2028",
      "url": "https://news.google.com/rss/articles/CBMiggFBVV95cUxOUnpDOFlVLW1rX1B1bFpNSTBNdXdoLTUzQWRHb3R2djEte...
```

## 64. Will Gedion Timothewos be the next Prime Minister of Ethiopia?

- Top market ID: `2063135`
- Condition ID: `0xb6d6f15a1b5d08753653f1867ccd6126badfbe182a75159a330dc7b15336b309`
- YES/NO price: `0.0025` / `0.9975`
- Duration: `51938 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/f5284c24-c7d7-48d9-b44c-70b2ae5141ba.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `2063135`
- Selected condition: `0xb6d6f15a1b5d08753653f1867ccd6126badfbe182a75159a330dc7b15336b309`
- Selected question: Will Gedion Timothewos be the next Prime Minister of Ethiopia?
- Matches top market: `true`

### Search Plan
- Keywords: `Gedion Timothewos, Prime Minister of Ethiopia, next Ethiopian prime minister, Ethiopia leadership succession, Abiy Ahmed successor, Ethiopian politics`
- Queries:
  - Gedion Timothewos next Prime Minister of Ethiopia
  - Gedion Timothewos Ethiopia prime minister succession
  - Who will be the next Prime Minister of Ethiopia Gedion Timothewos
  - Ethiopia leadership succession Abiy Ahmed Gedion Timothewos
  - Gedion Timothewos Ethiopian politics prime minister

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Gedion Timothewos next Prime Minister of Ethiopia | 10 | 11 | news:ok(15), reddit:ok(0) |
| Gedion Timothewos Ethiopia prime minister succession | 5 | 5 | news:ok(5), reddit:ok(0) |
| Who will be the next Prime Minister of Ethiopia Gedion Timothewos | 10 | 15 | news:ok(15), reddit:ok(0) |
| Ethiopia leadership succession Abiy Ahmed Gedion Timothewos | 0 | 0 | news:ok(0), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Abiy turns to Nile and Red Sea ambitions after Ethiopia election landslide - The EastAfrican | https://news.google.com/rss/articles/CBMixAFBVV95cUxQdXJjNFdMbkIxWjJGYXhwbmVHQnVoWDZvRFNjbUpQMExZX19Eb1ZwUS1uUXNrVk82VV9MbjFDVUJadFpSNkVxalo3bHdacG5vOUw1UHpkZDJFUlk2UTFfR0tpc0MyOGNsVWgwdEZpZ3BUQVR3R0J3My1CcGhYVnZDM1RRanJEOEN6V3dBZ0JFQnRLMlRIMEpkRExmNmJvTnBwYkRxNXJSZE4yREJFM0tFaHZJaEhZMkdtd3ljd0wzMDlNd1RD?oc=5 |
| news | Ethiopian Foreign Minister arrives in New Delhi ahead of BRICS Foreign Ministers' Meeting - ANI News | https://news.google.com/rss/articles/CBMi2AFBVV95cUxNWElfckJHU0tRR1NEZDhDNkNJazdPald3RjE4cXY3THR1RGNERTdkbU82V3BubGhLZkYxZ1d2eDItSHh3aVd1VGQtOVFOSTlrVW1xeVo2TjF1WTY5cGNkUVFVSldObVpldm1Ja0lJa2lLZXllY2V0YlVranZyUnFXMVphUE1FZmllOFY2YkVoU3UzRXJZZkVFaFJOMFhUaWxBMEJxbzFjRHNtSTV4Q2pSTW9ReEJjT0gyOFJ4OEJ3dmZzY3ZWSzg0MnpYSThwR0h1X1haZk56Smw?oc=5 |
| news | Ethiopian Prime Minister Abiy Ahmed Ali Meets with Wang Yi - fmprc.gov.cn | https://news.google.com/rss/articles/CBMidEFVX3lxTFBfdjd0VDJnMVJXcURsUE9XaDk2WHR4Y3FVMGlLYU5RQms2VTBGZWkxeVBiNzFuM0x0UG9Ya1A4YTRwZWRac3o3RExhd3ltNjN5YVhsUmtrSkwxU2dPaUlaTUpSOXRHazFRWEdxTFZzTUZpTGF3?oc=5 |
| news | Eritrea accuses Ethiopia of fabricating report its troops had crossed the border - BBC | https://news.google.com/rss/articles/CBMiWkFVX3lxTFBVd0thX1IyblA5T09QVkw5SHRxVmFScVBzTHpWSUtJTkFPX0x0eDRYeXlFRklUeUFfa1Z5Q0RNMms2RjVTMExfTHY3aEJnMnk5anc4andYUWh0dw?oc=5 |
| news | Ethiopia accuses Eritrea of preparing for war as Red Sea tensions rise - BBC | https://news.google.com/rss/articles/CBMiWkFVX3lxTFB5a0drN2F2VnFqVU9BWl9UNWxpeEFnTUkzUHkyVElmU29PTnJMMjY1RklMTnBhQlhsY0tmV3dPbFZiSXZBODhGWFZGZWRWZWJMR1BGS0NVSVZhQQ?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0100`
- Confidence: `0.2500`
- Edge: `0.0075`
- Reasoning: Gedion Timothewos is a senior Ethiopian official and currently appears active internationally as foreign minister, which gives him some nonzero succession plausibility. However, the evidence does not indicate any imminent leadership transition, weakening of Abiy Ahmed's position, or specific positioning of Gedion as successor. Most evidence instead shows Abiy continuing to act as prime minister amid foreign-policy and security tensions. The market price is extremely low, and Gedion may be slightly underpriced, but the evidence is too weak and indirect for a confident trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.01,
  "market_probability": 0.0025,
  "edge": 0.0075,
  "confidence": 0.25,
  "reasoning": "Gedion Timothewos is a senior Ethiopian official and currently appears active internationally as foreign minister, which gives him some nonzero succession plausibility. However, the evidence does not indicate any imminent leadership transition, weakening of Abiy Ahmed's position, or specific positioning of Gedion as successor. Most evidence instead shows Abiy continuing to act as prime minister amid foreign-policy and security tensions. The market price is extremely low, and Gedion may be slightly underpriced, but the evidence is too weak and indirect for a confident trade.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Ethiopian Foreign Minister arrives in New Delhi ahead of BRICS Foreign Ministers' Meeting - ANI News",
      "url": "https://news.google.com/rss/articles/CBMi2AFBVV95cUxNWElfckJHU0tRR1NEZDhDNkNJazdPald3RjE4cXY3THR1RGNERTdkbU82V3BubGhLZkYxZ1d2eDItSHh3aVd1VGQtOVFOSTlrVW1xeVo2TjF1WTY5cGNkUVFVSldObVpldm1Ja0lJa2lLZXllY2V0YlVranZyUnFXMVphUE1FZmllOFY2YkVoU3UzRXJZZkVFaFJOMFhUaWxBMEJxbzFjRHNtSTV4Q2pSTW9ReEJjT0gyOFJ4OEJ3dmZzY3ZWSzg0MnpYSThwR0h1X1haZk56Smw?oc=5",
      "summary": "Gedion Timothewos is serving in a high-profile role as Ethiopia's foreign minister, giving him national and international visibility."
    },
    {
      "source": "news",
      "title": "Chinese FM calls for pushing China-Ethiopia all-weather strategic partnership to new heights - CGTN",
      "url": "https://news.google.com/rss/articles/CBMixgFBVV95cUxOdFFuOWxXM1hkT21MRVdKWGtNMFVjVzBBNUJQMko4MVZwY21UaWNWS2k0em4tUnQ4bktOSl9OaWhhZ1lqWXJsbU9sZFZWano4YkNPdjVjVjU4VjVfMVR6VjZlQjRnc2N1dHNYbVBGS2hac3RyN1J5Y1V0S0RaV0pMeTlzdWlhc0xvSFFkNlNtSDBXMWIwdmNZbE5udTB0ZEk4dUxvLVA1Uk1iWGZqbWlYbDhhRUR4bVVyY0lPNGtfWDRqTjBaemc?oc=5",
      "summary": "Foreign-policy engagement involving Ethiopia may increase the prominence of senior diplomats s...
```

## 65. Will Katie Britt win the 2028 Republican presidential nomination?

- Top market ID: `561992`
- Condition ID: `0x61a1278884fa70d68d4bcaaf72fad55bbdb063cac28c6947472ca91635fab10f`
- YES/NO price: `0.0085` / `0.9915`
- Duration: `80252 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/6469a7a2-0d67-4f63-aff6-2bbbc2e71f72.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561992`
- Selected condition: `0x61a1278884fa70d68d4bcaaf72fad55bbdb063cac28c6947472ca91635fab10f`
- Selected question: Will Katie Britt win the 2028 Republican presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Katie Britt, 2028 Republican presidential nomination, 2028 GOP primary, Republican nominee 2028, US presidential election 2028`
- Queries:
  - Katie Britt 2028 Republican presidential nomination
  - Katie Britt 2028 GOP primary odds
  - 2028 Republican nominee Katie Britt prediction market
  - 2028 Republican presidential nomination candidates Katie Britt
  - US 2028 Republican nominee prediction market

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Katie Britt 2028 Republican presidential nomination | 10 | 16 | news:ok(15), reddit:ok(1) |
| Katie Britt 2028 GOP primary odds | 5 | 5 | news:ok(5), reddit:ok(0) |
| 2028 Republican nominee Katie Britt prediction market | 4 | 4 | news:ok(4), reddit:ok(0) |
| 2028 Republican presidential nomination candidates Katie Britt | 10 | 15 | news:ok(15), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| reddit | US Presidential Elections from 2028-2040 | https://www.reddit.com/r/imaginaryelections/comments/1hcizv4/us_presidential_elections_from_20282040/ |
| news | Republican Presidential Nominee 2028 Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxQdUx0eFBhRGhYdWNMbVBQWDlfUnhJbHB3Z0tSY2dmSHlEQU52dWFBRUlTU0dEcnZhMzRwRC1LRm1udUFMQXRfeHdfU19YMXJoN1hNU01SZVB0TzdXRXRYNUhQVlhkbDdXRUg4NVJsNGtCZ0FYb0ZuZ3lhbElPS25CcXJFa1JJd00?oc=5 |
| news | Katie Britt for president? Alabama senator on the not-so-short list to succeed Trump in 2028 - AL.com | https://news.google.com/rss/articles/CBMi1wFBVV95cUxQZ1RrWEdxVmR4YlREYzBxVUk5U0Y4dnZ5bHhfSUhuVm1Qdlkta2x6OXNJWDV0UDlhbXNHb1U2SlhBSHBvMDkxOFZCUm5uSVVDSDY4ZTNKRjBBRTNNT1R1YVdWZXl5REZYZ0h5WjV5aVVmRHZXS2VEal9rNVJtaW5ZSnlobUdEV1habEhuZDBUMGtlWEtENGl3dVNQX0U2OVg0WXN6ekVRdlBIN0JPWXRuU0F5R1JabG95djBpWGYxa0tpSVdhODFKbDZTengwOVgtSmJtMEFYa9IB6wFBVV95cUxQRVVwX2RYTVhyaWRaaGxOR08yMDh3dWJJYnJvY2RnR1JOTERNRUNvX3BXUEtkUEoyV2tHLTZXMkFiYXFYOVBDdnNOdjNzNTJiNjBkS28taXJZazBFQmFtbjRLT0F2bDItUHVPbzRLczVwNlBhSkdXcFktMHJpczYwNVd2SmVtMll6YUZ2VjBOTEVtSlBMZEp5M0F4UkhRcHhHcTREUVNEZ3lUSEtLbGtyQUJkTkpQYXV6SVE4akFNX2J5UjRnN1c4NU54eFZWXzVYb0k2bk8wTHg2U2IxY0ZiUFRER0p6dmEzQ0M4?oc=5 |
| news | President Katie Britt? NY Times speculates on potential 2028 run \|… - 1819 News | https://news.google.com/rss/articles/CBMimgFBVV95cUxNLXBSVHlqWjZodjJENU5OWWZiOWF2SHpwaHNPSkl4VDd6WUJPMDNxS1VrejNWR3BOS1NjNFZHZFZwYTNWZ3Q1cWxITENta3F3TVFaaDZodVQzLVZJM1E3R1llbUNTRmFDYTIzVnMzVEd4UlJ3bFpKa1YzTVpJX0hYR2FPdGFRNmRNR0k0c2RzZDhJbkx2ZFFxSW93?oc=5 |
| news | 2028 Republican Nominee Odds for President - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxNSWc4eWU4d3p5UDMyWUtNTlA0eUlIMktvQkJVaE9KaXhCMXZkU29yRzFKc0NhOUstUHhJdDc4aE9USlBLTGhNMUJjNlV5WXBXZWNxT25NTFpVbEZFa1Bydk5XU05hcnQ3ZzZ0Ri1lcW94Uld0VjRZS0F3UTM3WUhMSzRrSQ?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0070`
- Confidence: `0.3500`
- Edge: `-0.0015`
- Reasoning: Katie Britt is being mentioned by some outlets as a possible 2028 Republican contender and appears on long lists of potential successors to Trump, but there is no strong evidence that she is preparing a serious campaign or has a national polling/fundraising base comparable to likely frontrunners. Current reporting points to JD Vance and other higher-profile Republicans as much stronger contenders. The market price of 0.85% is already very low and roughly consistent with a long-shot possibility, so the evidence does not justify a strong yes or no position.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.007,
  "market_probability": 0.0085,
  "edge": -0.0015,
  "confidence": 0.35,
  "reasoning": "Katie Britt is being mentioned by some outlets as a possible 2028 Republican contender and appears on long lists of potential successors to Trump, but there is no strong evidence that she is preparing a serious campaign or has a national polling/fundraising base comparable to likely frontrunners. Current reporting points to JD Vance and other higher-profile Republicans as much stronger contenders. The market price of 0.85% is already very low and roughly consistent with a long-shot possibility, so the evidence does not justify a strong yes or no position.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Katie Britt for president? Alabama senator on the not-so-short list to succeed Trump in 2028 - AL.com",
      "url": "https://news.google.com/rss/articles/CBMi1wFBVV95cUxQZ1RrWEdxVmR4YlREYzBxVUk5U0Y4dnZ5bHhfSUhuVm1Qdlkta2x6OXNJWDV0UDlhbXNHb1U2SlhBSHBvMDkxOFZCUm5uSVVDSDY4ZTNKRjBBRTNNT1R1YVdWZXl5REZYZ0h5WjV5aVVmRHZXS2VEal9rNVJtaW5ZSnlobUdEV1habEhuZDBUMGtlWEtENGl3dVNQX0U2OVg0WXN6ekVRdlBIN0JPWXRuU0F5R1JabG95djBpWGYxa0tpSVdhODFKbDZTengwOVgtSmJtMEFYa9IB6wFBVV95cUxQRVVwX2RYTVhyaWRaaGxOR08yMDh3dWJJYnJvY2RnR1JOTERNRUNvX3BXUEtkUEoyV2tHLTZXMkFiYXFYOVBDdnNOdjNzNTJiNjBkS28taXJZazBFQmFtbjRLT0F2bDItUHVPbzRLczVwNlBhSkdXcFktMHJpczYwNVd2SmVtMll6YUZ2VjBOTEVtSlBMZEp5M0F4UkhRcHhHcTREUVNEZ3lUSEtLbGtyQUJkTkpQYXV6SVE4akFNX2J5UjRnN1c4NU54eFZWXzVYb0k2bk8wTHg2U2IxY0ZiUFRER0p6dmEzQ0M4?oc=5",
      "summary": "Britt is reportedly on a list of Republicans discussed as possible successors to Trump in 2028, indicating at least some elite/media speculation around her candidacy."
    },
    {
      "source": "news",
      "title": "President Katie Britt? NY Times speculates on potential 2028 run |… - 1819 News",
      "url": "https://news.google.com/rss/articles/CBMimgFBVV95cUxNLXBSVHlqWjZodjJENU5OWWZiOWF2SHpwaHNPSkl4VDd6WUJPMDNxS1VrejNWR...
```

## 66. Will Elon Musk win the 2028 Republican presidential nomination?

- Top market ID: `561990`
- Condition ID: `0xfbb80ea5f8fc02ee7df8bd4f58790e1d04b874078a49a7b7028a74a2075100c9`
- YES/NO price: `0.0095` / `0.9905`
- Duration: `86604 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/8354e265-7051-4c61-80f5-923dfc971df2.json`

### Market Selection
- Selected ID: `561990`
- Selected condition: `0xfbb80ea5f8fc02ee7df8bd4f58790e1d04b874078a49a7b7028a74a2075100c9`
- Selected question: Will Elon Musk win the 2028 Republican presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Elon Musk, 2028 Republican presidential nomination, Republican Party, GOP nomination, 2028 U.S. presidential election`
- Queries:
  - Elon Musk 2028 Republican presidential nomination
  - Elon Musk GOP nomination 2028
  - 2028 Republican presidential primary Elon Musk
  - Elon Musk presidential eligibility 2028
  - 2028 Republican nominee prediction market Elon Musk

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Elon Musk 2028 Republican presidential nomination | 10 | 22 | news:ok(15), reddit:ok(7) |
| Elon Musk GOP nomination 2028 | 10 | 31 | news:ok(25), reddit:ok(7) |
| 2028 Republican presidential primary Elon Musk | 10 | 34 | news:ok(15), reddit:ok(19) |
| Elon Musk presidential eligibility 2028 | 10 | 15 | news:ok(15), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | 2028 Republican Presidential Nominee: J.D. Vance Increases Lead on the Prediction Markets - Covers.com | https://news.google.com/rss/articles/CBMikAFBVV95cUxQUkVJS0JtWE5zdGVsMlBsc3g0ckpMSk5MTUwwSXlIaEFaLXh2Y1RHRF9XeEFSWUhHUGxmMkV6Tnhnc1VUNTdONE9mRXhsUS1rZGVIdWpTb1J0VE1IWE5kcUJOYUpWVEpkS0J3RUtuc1h5UGZWVklUQVl5a1BoT01TY3pfY2NybTVCZ3loRnJWcFY?oc=5 |
| news | 2028 Republican Nominee Odds for President - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxNSWc4eWU4d3p5UDMyWUtNTlA0eUlIMktvQkJVaE9KaXhCMXZkU29yRzFKc0NhOUstUHhJdDc4aE9USlBLTGhNMUJjNlV5WXBXZWNxT25NTFpVbEZFa1Bydk5XU05hcnQ3ZzZ0Ri1lcW94Uld0VjRZS0F3UTM3WUhMSzRrSQ?oc=5 |
| news | How a Pennsylvania Supreme Court election could influence the 2028 presidential race - ABC News - Breaking News, Latest ... | https://news.google.com/rss/articles/CBMitwFBVV95cUxNLV9VbG1DdGxkRWtMaFFVWHJIM3p1OHN3eGpwLVM2cWp0Z0pLQ1hMamdpNzhJVGNrZHF3UkRwSnUxRExoRkJkQVY5OXdUUEFhMHk0Z19PRFVSdEhEWFBvRUZVTmxUNnJ1d3N6TEg5bllVdjBKM2NRQmlHTHNyN2lybWVLNU9lRGdlVmp2QUdhS0JKdHhTajE3ZUpSeUpkdVo0YjJiVWQtcm83a0lxQTFYeXlEMVNWdjjSAbwBQVVfeXFMTmFHY2Z0V0pDdmNPcVpyVVhTOHN4SHVMV2dPbGJmeXljLU14dnBSdkVLTzE4NzEzak1vWGc2QWNkUHFlN1ZMaWdmNnJaNExFS05uZ0VTcWhxZVd2aG5KQ3l2MzlKaTZYNU5fZWdGTGtkelA5MEsyYUVsTjVPb0dzTUc5aC1YaTFvNEo5UUJLMk9HY05TSEZrcFhXR0xJTTVJNS1VMHVjTk9UV1AyWWpUZ24xWnh5UkxiLW1BNEM?oc=5 |
| news | Who will be the Republican nominee for president in 2028? Here’s what gamblers think... - NJ.com | https://news.google.com/rss/articles/CBMiwAFBVV95cUxPYmd1RlR3Yl9ReUUxbS1hQnJvb05HT1RuX3p5RldRZjRIWW9VOWVjS2diZnVDZWNGMmU5dUlJUkplek1TckNEUy1ma1dqZ21jaG9relFnLXhSRy1nbF8yRWxIeGFrazZ0OVR5eFI1M1VzUHBpTFI0V1Ruc1FRY1FYNU5IbXVnSzRyOXdxSmVrVlNzdGpBYmZRYWttY2E2X21HSnhVT1c2RVBaeS1ycFgzVElPbE1RQUJ6ZXMxQ0lXRjPSAdQBQVVfeXFMTThpMkZ4N2h5MFp4WllkWUtYMTdSV3ZPR3BGdjQyLWp5ZmJmWWI0OElnMTZiUnc4YmxraG5Kc2k0clJTQ3pBTTZJdjJ4NTVid3NwTEEtZmZNNWN0TXlNSnVhTXRLVXhYcy1MTGRQZTBEUXRtcUZSZllxdExYa2dMRTNQSTdZODhaYWdJWm84aFppdmVBZW5TXzhiV2hGQXZmLU9vZlpXOHh0am95bi1YT1Q3TzI1MGIwTkxWdUdlUXdHOVpCVXJOMXE0a1ZWR1oxcm1OeUM?oc=5 |
| news | Iran War Spotlights Rubio Vs. Vance 2028 Battle—Who Will Billionaires Support? - Forbes | https://news.google.com/rss/articles/CBMipgFBVV95cUxOazRsSDE4bHJobzVteE9WNGRWWjJTMDJZLXNpaUw5OXRrbnFLYnZQYzlBa0U3NG5aM3NJRnIwMjE0SVBCMG92ZUNsRTV0bkxublpNeGw2d2RMbVpSbEdyenVfSV9sLXBsMnNIZ3lfTnJkSzRjd0ltWVo4YXRIRlY2S0RlY3dUZzg5bkMxOG9GOTJyejdkMkNFVU1OZTNhNm80cWZDOExn?oc=5 |

### LLM Decision
- Action: `BuyNo`
- Probability YES: `0.0010`
- Confidence: `0.9200`
- Edge: `0.0085`
- Reasoning: Elon Musk is constitutionally ineligible to be U.S. president because he was born in South Africa and is not a natural-born U.S. citizen. While the question is technically about the Republican nomination rather than the presidency, a major party nominating an ineligible candidate is extraordinarily unlikely. Recent coverage also points to Musk acting as a donor, party-builder, or kingmaker rather than a GOP candidate, with attention focused on JD Vance, Marco Rubio, and other eligible Republican successors. The market price near 1% appears too high.

LLM raw output excerpt:

```json
{
  "action": "buy_no",
  "probability": 0.001,
  "market_probability": 0.0095,
  "edge": -0.0085,
  "confidence": 0.92,
  "reasoning": "Elon Musk is constitutionally ineligible to be U.S. president because he was born in South Africa and is not a natural-born U.S. citizen. While the question is technically about the Republican nomination rather than the presidency, a major party nominating an ineligible candidate is extraordinarily unlikely. Recent coverage also points to Musk acting as a donor, party-builder, or kingmaker rather than a GOP candidate, with attention focused on JD Vance, Marco Rubio, and other eligible Republican successors. The market price near 1% appears too high.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "America Party launched: Is Musk running for president in 2028? Who's funding? Any other leaders? | Hindustan Times",
      "url": "https://news.google.com/rss/articles/CBMi-wFBVV95cUxOQlF4XzYxaUJTNXI4MG9QeHB4eVF2QUp0a25Fam43LWtNZmJReTU0QkwwQUVtWXpSVjdWVDdBcWpYcFZkLUVMS0RNNDRLMlVMTEZvZXkyaXY5QWMyT09aejdiV1YxX1BtX0RqS1lnemVIZlJXWkV1YVNxX1g3NDVFSjVUSGFRaHFEaXQzc2ZIV1c0TDVDR1FPU0lxVDl1VjdFc2c0YkFsT1otVlU2TVlyNmNPeTVFaHhUSDA5R1Nyei01MEpzZ2pZMEVndXBwdUlkdUdkX0huVEZBYzkzQ20zNV9RTk5QRDF2NjhxaC1MeERfRFI0UkJubVBzONIBgAJBVV95cUxPS3loYkNJUEJpZlZPVkxEeFg5bVJMaHBTMmIwQjF1eUZnZmJnbUZRMk1zUHNqV29GckZmd0QxZGtnVkVTWWVFbFBzQy1nOGtiSlF6Tl9fUmw4eHVDb0tqVmF5X3QxbE1kWGFQSnJZOXRCLTU1RHdUckQzS2dXT1lOQjlVTUZKVGNiYUhvTzNZWm0zWGUzcm1PeEU0QVhqYU5JZFRjRWk3TUppNXBncTJVaEg0T3BrMmwwQ09ETnNrOFBYZUZBNUN2d0tHTUxrSVR0WEZtbGZtbnpMS05leWdSQzB3bVBFN3kyd1pBTFc3REVOdFdFUzhLRERkZTkzdmtp?oc=5",
      "summary": "Musk's launch of an America Party has generated speculation about 2028 ambitions, but this is outside the Republican nomination path."
    },
    {
      "source": "news",
      "title": "Elon Musk announces new 'America Party', but can he be US president?",
      "url": "https://news.google.com/rss/articles/CBMi0AFBVV95cUxPZUNZVlV6MlF5aFR4MUpGRTBn...
```

## 67. Will Kim Kardashian win the 2028 Republican presidential nomination?

- Top market ID: `562003`
- Condition ID: `0x414378275cb214b747245942be889ee1e077c56d1c00eb4d726629c95f22b5a5`
- YES/NO price: `0.0085` / `0.9915`
- Duration: `55905 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/9e61a67d-6667-49b2-b77d-a66fa97a9f90.json`

### Market Selection
- Selected ID: `562003`
- Selected condition: `0x414378275cb214b747245942be889ee1e077c56d1c00eb4d726629c95f22b5a5`
- Selected question: Will Kim Kardashian win the 2028 Republican presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Kim Kardashian, 2028 Republican presidential nomination, Republican Party, 2028 US presidential election, GOP nominee`
- Queries:
  - Kim Kardashian 2028 Republican presidential nomination
  - Kim Kardashian GOP nominee 2028
  - Kim Kardashian presidential run 2028 Republican
  - 2028 Republican presidential nomination candidates Kim Kardashian
  - Kim Kardashian politics Republican 2028 election

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Kim Kardashian 2028 Republican presidential nomination | 10 | 15 | news:ok(15), reddit:ok(0) |
| Kim Kardashian GOP nominee 2028 | 7 | 7 | news:ok(7), reddit:ok(0) |
| Kim Kardashian presidential run 2028 Republican | 10 | 15 | news:ok(15), reddit:ok(0) |
| 2028 Republican presidential nomination candidates Kim Kardashian | 10 | 15 | news:ok(15), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| news | Republican Presidential Nominee 2028 Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxQdUx0eFBhRGhYdWNMbVBQWDlfUnhJbHB3Z0tSY2dmSHlEQU52dWFBRUlTU0dEcnZhMzRwRC1LRm1udUFMQXRfeHdfU19YMXJoN1hNU01SZVB0TzdXRXRYNUhQVlhkbDdXRUg4NVJsNGtCZ0FYb0ZuZ3lhbElPS25CcXJFa1JJd00?oc=5 |
| news | 2028 Republican Nominee Odds for President - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxNSWc4eWU4d3p5UDMyWUtNTlA0eUlIMktvQkJVaE9KaXhCMXZkU29yRzFKc0NhOUstUHhJdDc4aE9USlBLTGhNMUJjNlV5WXBXZWNxT25NTFpVbEZFa1Bydk5XU05hcnQ3ZzZ0Ri1lcW94Uld0VjRZS0F3UTM3WUhMSzRrSQ?oc=5 |
| news | Gavin Newsom’s Chances of Beating JD Vance in 2028 Presidential Election - Newsweek | https://news.google.com/rss/articles/CBMigwFBVV95cUxPS25FQ1Q2REh0TVUzSjVpYUlNSTJkM1B6WmpacHplLXhGMG4ydUJmYXNKTDBmQkowV1Bncy1Da2xOZEF3YmlZQWszM3d0akp4cFRCNjVVaWJhV3ZPYUhXT05QbjJIWllkWjNqZy1qWVVESVJkU3BfVWtkemw0Uml5TlcyOA?oc=5 |
| news | Kris Jenner Urging Daughter Kim Kardashian to Consider Pivoting to a Career in Politics - National Enquirer | https://news.google.com/rss/articles/CBMiuAFBVV95cUxNVWpzTTNldVBrbV9GdUd5MG5pUGZTR203MzFrRVhseW9OUFIxMHJkWGx1Q2VnTU9fM2UzaTBNQmJCb29XUzZSTlBFZV8tbVpxc2dxREp1ODJRTVE3TllQY2FkMXBDUjI3LTBrSnRPeWVrZWpJSHI2Y0U0bEoyM3BJQnRBRTVkRkw0VWNEUXZ1ZUJNTFp0dl9qRUN2QmJMN08tLXlTSHBWYzJCOEJrVDlINFRzaDM3cFFw?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0010`
- Confidence: `0.6200`
- Edge: `-0.0075`
- Reasoning: There is essentially no credible evidence that Kim Kardashian is preparing a serious 2028 Republican presidential campaign, let alone one capable of winning the nomination. The only directly relevant pro-YES item is a tabloid-style report that Kris Jenner is encouraging her to consider politics, which is far short of candidacy evidence. Available 2028 GOP nomination coverage focuses on conventional Republican figures such as JD Vance and Sarah Huckabee Sanders, not Kardashian. The market price of 0.85% appears high relative to the evidence, but because this is a very low-probability novelty/longshot market with weak evidence and potentially poor liquidity, no_trade is preferable to an aggressive position.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.001,
  "market_probability": 0.0085,
  "edge": -0.0075,
  "confidence": 0.62,
  "reasoning": "There is essentially no credible evidence that Kim Kardashian is preparing a serious 2028 Republican presidential campaign, let alone one capable of winning the nomination. The only directly relevant pro-YES item is a tabloid-style report that Kris Jenner is encouraging her to consider politics, which is far short of candidacy evidence. Available 2028 GOP nomination coverage focuses on conventional Republican figures such as JD Vance and Sarah Huckabee Sanders, not Kardashian. The market price of 0.85% appears high relative to the evidence, but because this is a very low-probability novelty/longshot market with weak evidence and potentially poor liquidity, no_trade is preferable to an aggressive position.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Kris Jenner Urging Daughter Kim Kardashian to Consider Pivoting to a Career in Politics",
      "url": "https://news.google.com/rss/articles/CBMiuAFBVV95cUxNVWpzTTNldVBrbV9GdUd5MG5pUGZTR203MzFrRVhseW9OUFIxMHJkWGx1Q2VnTU9fM2UzaTBNQmJCb29XUzZSTlBFZV8tbVpxc2dxREp1ODJRTVE3TllQY2FkMXBDUjI3LTBrSnRPeWVrZWpJSHI2Y0U0bEoyM3BJQnRBRTVkRkw0VWNEUXZ1ZUJNTFp0dl9qRUN2QmJMN08tLXlTSHBWYzJCOEJrVDlINFRzaDM3cFFw?oc=5",
      "summary": "A tabloid report claims Kardashian's mother is encouraging her to consider a political career. This is weak evidence of possible political interest, not evidence of a 2028 GOP presidential run."
    },
    {
      "source": "news",
      "title": "Kim Kardashian’s bestie, Jonathan Cheban, parties in D.C.",
      "url": "https://news.google.com/rss/articles/CBMivAFBVV95cUxOaDYxTV90QW5STkhKMlRRR2FudUtmdkFWYlJrZnVDakFPS21Xdm5jVXZwS1JlVGI3Z3JfYWV0NmtMT1VQMUJpZVdVSzN3OC0xWEg0QnhBOXJ5Tms2azQ1a0VYRmFrbExTa2pDMHBBak8wOHloczRzQ2xzT0tPeU9iRDEyR0lScGFPQnoxeG1TamNYa1FQTVZKcE5oV1ZPaEl0NjRBLXdJLTBobVlGNnREcEZJb1BtMkVBSndjUQ?oc=5",
      "summary": "A social ...
```

## 68. Will Nikki Haley win the 2028 US Presidential Election?

- Top market ID: `561245`
- Condition ID: `0xe0173375b7eaccb836f7b92d28a9a2d1cc69e54e5a65fae89a5d7e49aadd332e`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `48245 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/59437cbf-87aa-446b-8602-216bea5effa6.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561245`
- Selected condition: `0xe0173375b7eaccb836f7b92d28a9a2d1cc69e54e5a65fae89a5d7e49aadd332e`
- Selected question: Will Nikki Haley win the 2028 US Presidential Election?
- Matches top market: `true`

### Search Plan
- Keywords: `Nikki Haley, 2028 US Presidential Election, 2028 Republican nominee, 2028 presidential winner, US presidency 2028`
- Queries:
  - Nikki Haley 2028 presidential election odds
  - Nikki Haley win 2028 US Presidential Election prediction market
  - 2028 US Presidential Election winner odds Nikki Haley
  - Nikki Haley 2028 Republican nominee odds
  - 2028 presidential election prediction market Haley

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Nikki Haley 2028 presidential election odds | 10 | 18 | news:ok(15), reddit:ok(3) |
| Nikki Haley win 2028 US Presidential Election prediction market | 10 | 15 | news:ok(15), reddit:ok(0) |
| 2028 US Presidential Election winner odds Nikki Haley | 10 | 15 | news:ok(15), reddit:ok(0) |
| Nikki Haley 2028 Republican nominee odds | 10 | 18 | news:ok(15), reddit:ok(3) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | 2028 US Presidential Election Odds (Winner) - DeFi Rate | https://news.google.com/rss/articles/CBMifEFVX3lxTE5saTRjNEJqa2hnV0lwMDFacEhmNFM4YmlucmxSdXZpNFdhTWw0TW9RMzIwT2w4WTJJWXlXMHdJZkJCd0drN1lCMHdhSEYzRE44LU9yZF81VDdOdWxXVnNlU0F1cTBvRDY4bmd0WGlVNlZrM3pISGhlZGRZbm4?oc=5 |
| news | Beshear, Newsom, Vance top picks in 2028 US presidential election betting odds - Asbury Park Press | https://news.google.com/rss/articles/CBMiwwFBVV95cUxPUHV6LVdOSVVZem90ZDJhYnUtY1FHX3RaNERyLUtxVE1PMERoM01va1VteVA0X2d4OWpsVTVTYzRNOENydzMteHdFUTMyeHZzVVUwNHludVdmZmJQcTl3aG9ib1ZmYmxVQTRRenBsZC10UW8zN1Y3b1dGeWhWb0twNXlGSm5GeXFsdDdHbkh0c280VzMtaHI3ZVVSbDk5UF9DSXhiYzBWMEtiSl9rMzlvVFJBdEVxQXlsZ1JZa0s2djI1ZkE?oc=5 |
| news | Betting odds for 2028 presidential election revealed — here’s who the market says is most likely to be our 48th prez - N... | https://news.google.com/rss/articles/CBMilgFBVV95cUxPYjZNdUNCQTRnTTlFSG1FN3hpRWhqdVBrSnBLcjhWRVpwMjAwQ1p4MzEwUUR4LUhJbEhYWHlvUWRYdFM1aFNYVUJ6RjZoNjNseWV0RlpCYW51ZXdsNWJ1dVVRUXlrV3pIM0UwVjI5WENMUDBYSTVxRFY3R3JhTGU0elNJZHBnSVp4RDkwcEdIczBRTHBMUmc?oc=5 |
| news | 2028 Presidential Election Betting Odds: Where Trump Jr., Obama, Shapiro and AOC are ranked - PennLive.com | https://news.google.com/rss/articles/CBMizgFBVV95cUxOano1UzRQUHJXSlcwY1ZoZ2xXUThCeW5vdDJ6YmJFVUY0eU9yOW8xeFJqV0NyNV9TV0FUU0lKbVNkOE4wc1VTOTFQenFZVUpOYU9ueTZLdU5tRVZaclRTeGhOZzhUNFJGeW8zZVZIdERUUl95NVdZTWdPQlY2U2FYRTlrZGhPdG1qb0NhVW10VlNlSHQ3aVhXV3ZKUlZHRmxRLXJjXzdYOG1XYkVzSnlHUkZhVkRqN25GWlBKMDh6S0lxMUhRNTVncjVULXVCZ9IB4gFBVV95cUxOR2lNOW91TjA0dHE1X3pEbFpLdHRJd1hhWjFfNVlsOEc3b0R6ZThhazZudE5ra0ZsSmhHYk0xVGdVZ0xMSkIxU1puTjUtenR5Q1hURjRZdndDVEh5M3lqM0VwYzF4aXB0RmRxWlY5V3lvajJfTGhzN05nSjhMNTlJbXA5M0Q4U3NlbEhQY1lYeFI1VFFGYmhTaDNlUjNVT3E3QWNIWGpNUHk5aVJLRURWNEZUeVd0U3o2RVlUdXBsWWtYeHhocmNFbTNVOFhqNEFrUEMzZWVyVFVaNGQzQm94U09B?oc=5 |
| news | Democrat 'Neck And Neck' With Vance In Latest 2028 Presidential Odds - WBZ NewsRadio 1030 | https://news.google.com/rss/articles/CBMiwgFBVV95cUxPU0IyVmF0bW5GMnZjOHhNc2NXU2F5Z3VLc2kyUHp1MDdhUEpaZWlDZFVibnVxM0pHYUJNaXJqdFp2di1QRVdQTUxiN3dURjU4WTF1OWZacFBMSzJpbldnakFFZldubm80NklsTUdXcFdtbE5OenRLU2xKRnI4RC1hQWVlWjZTT0ZRektSaTBiaENZWm81OGFicUhMMXlER1NOSGs3dXk5V2VXbjVLOVNCRGs1VXkzbk5kamFhZmxYaXBlZw?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0080`
- Confidence: `0.3200`
- Edge: `0.0015`
- Reasoning: Nikki Haley is a nationally known Republican with prior presidential-campaign experience, so her chance is not literally zero. However, the available evidence points to the 2028 GOP field being dominated by JD Vance, Marco Rubio, Ron DeSantis, Donald Trump Jr., and other Trump-aligned figures, while Haley is not highlighted as a leading contender in most current odds or polling coverage. Her path likely requires winning the Republican nomination first, which appears difficult given the party's current direction, and then winning the general election. The market price of 0.65% is low but broadly plausible; any estimated edge is small and based on weak early-cycle evidence, so no trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.008,
  "market_probability": 0.0065,
  "edge": 0.0015,
  "confidence": 0.32,
  "reasoning": "Nikki Haley is a nationally known Republican with prior presidential-campaign experience, so her chance is not literally zero. However, the available evidence points to the 2028 GOP field being dominated by JD Vance, Marco Rubio, Ron DeSantis, Donald Trump Jr., and other Trump-aligned figures, while Haley is not highlighted as a leading contender in most current odds or polling coverage. Her path likely requires winning the Republican nomination first, which appears difficult given the party's current direction, and then winning the general election. The market price of 0.65% is low but broadly plausible; any estimated edge is small and based on weak early-cycle evidence, so no trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "13 potential 2028 presidential candidates for both major parties - The Week",
      "url": "https://news.google.com/rss/articles/CBMigwFBVV95cUxNaXJOaHlmbXBaZjdkNnpJV3RpeWI5VEg0LXNHZ3g0T2s4em1zbHNiTHdUNUZNcUw5NjJyWmtLMDk3dVZNV1hfUF9idldfNU1acjJaOWdRc3l6cVhmZ1paVGp4LWtCWDQ5NThVZUd3amc5MG80NnhrQzJpUHM1bXphSGZiMA?oc=5",
      "summary": "Haley remains in the broader universe of plausible 2028 presidential figures due to her national profile and prior campaign experience."
    },
    {
      "source": "news",
      "title": "Four reasons why Nikki Haley may be staying in the race for the Republican nomination - Brookings",
      "url": "https://news.google.com/rss/articles/CBMivgFBVV95cUxQNGlVZVFEblExaWdWQ1N6TmNha01GZ0tJVHVENnFHQkNyR2dodXRDbnY4RFo0Y2ZkaWhUUndDeWlaWjdpTGE0OTFaNGtucTJBSS1aQ0lJMmFDTmozSkM0T1RvWmRvNzBVeEVGZktQSDh1NXc0RlhKYlJDQS1mRVlPYVkxVUt4U2FIbGxiT3pmcWNsbWtLS0pXSTNmcDdUVlpOQU4zX1VOM3d1UDJTQ1RBVnhpaENteERCaDc1QU5R?oc=5",
      "summary": "Brookings argued Haley's 2024 persistence could help preserve her political relevance and position her for future op...
```

## 69. Will Elise Stefanik win the 2028 Republican presidential nomination?

- Top market ID: `561987`
- Condition ID: `0x655b4bfdfa55a95c24d6e9bf7e7cd62f1b57da9a1f4c7f40f090b8ba847dffa2`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `74811 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/df80cd0a-0838-4494-8193-2ccb931feebb.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561987`
- Selected condition: `0x655b4bfdfa55a95c24d6e9bf7e7cd62f1b57da9a1f4c7f40f090b8ba847dffa2`
- Selected question: Will Elise Stefanik win the 2028 Republican presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Elise Stefanik, 2028 Republican presidential nomination, 2028 GOP primary, Republican nominee 2028, US presidential election 2028`
- Queries:
  - Elise Stefanik 2028 Republican presidential nomination prediction market
  - Elise Stefanik 2028 GOP primary odds
  - 2028 Republican nominee prediction market Elise Stefanik
  - 2028 Republican presidential nomination odds
  - Will Elise Stefanik run for president in 2028

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Elise Stefanik 2028 Republican presidential nomination prediction market | 10 | 10 | news:ok(10), reddit:ok(0) |
| Elise Stefanik 2028 GOP primary odds | 10 | 11 | news:ok(11), reddit:ok(0) |
| 2028 Republican nominee prediction market Elise Stefanik | 10 | 11 | news:ok(11), reddit:ok(0) |
| 2028 Republican presidential nomination odds | 10 | 25 | news:ok(15), reddit:ok(11) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Republican Presidential Nominee 2028 Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxQdUx0eFBhRGhYdWNMbVBQWDlfUnhJbHB3Z0tSY2dmSHlEQU52dWFBRUlTU0dEcnZhMzRwRC1LRm1udUFMQXRfeHdfU19YMXJoN1hNU01SZVB0TzdXRXRYNUhQVlhkbDdXRUg4NVJsNGtCZ0FYb0ZuZ3lhbElPS25CcXJFa1JJd00?oc=5 |
| news | 2028 Republican Nominee Odds for President - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxNSWc4eWU4d3p5UDMyWUtNTlA0eUlIMktvQkJVaE9KaXhCMXZkU29yRzFKc0NhOUstUHhJdDc4aE9USlBLTGhNMUJjNlV5WXBXZWNxT25NTFpVbEZFa1Bydk5XU05hcnQ3ZzZ0Ri1lcW94Uld0VjRZS0F3UTM3WUhMSzRrSQ?oc=5 |
| news | Elise Stefanik’s Chances of Beating Kathy Hochul to Flip NY for GOP—Polls - Newsweek | https://news.google.com/rss/articles/CBMiqgFBVV95cUxPYmJzczl4aEJGZExyT1NYUlpIY3dwdVI0dVN5MWVycEJZN3liOFRkV2tqNVZzOHpFZUUxVmNlT1IxcHZxSF9TUjFWT2dHUHltMjRZV2xKTzFZRnFScVR4QzlYNXlkOVBEUmtJU3BxUDlVTnhNbExKSTQxc2NBcC1Wb0hWRDI1aGNVZGFVVXZxVW5sVkhEMDVCa1o4c19zLUcyVlNuZDZkOG5zUQ?oc=5 |
| news | Which 2028 Presidential Wannabe Had the Best Year? - Politico | https://news.google.com/rss/articles/CBMiogFBVV95cUxObndyUUxPVjBOT1M4V3M1ckJyb2k1TERYblBKc3AwaTVmd0wzbFZWakZGbkE4ak9YckFtYUhJMFQtN1Nsbm8zX0UtT3RhREVPNjRDY09hUm5TX3RVLU51Q0JPNGJNTUpJUkRSakY5ejljWFJicF9tNFVaUmtjQzk0Mnp6aFJqQkc4VHh1Nl9PWXV0Z0V3UHlMYkxDWkYwSFBJNUE?oc=5 |
| news | Trump predicts Rep. Elise Stefanik will be president 'in about 6 years' - Business Insider | https://news.google.com/rss/articles/CBMiowFBVV95cUxOQmxDb2l3WVNhYXN0VlY4S2htMGE1OHF5ZGZZeHExNzNrYlQ5UkZxNHlYdkhZbkI4cWRRN1kzenZocFR0T3pFcGdfOW9MU2UzWE1wb2x1WlNuZ2kxZlVYNmNvNkxlTXRDQlVwZ21yQ2xQVHZ0QnFmZ1ZzeVRpMXJ0dG95NTVOVFhnSWhHdkJ4MmwtY2lfNkJ6eTJJcXF0dC04R0hJ?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0070`
- Confidence: `0.4200`
- Edge: `-0.0005`
- Reasoning: Elise Stefanik has some national Republican profile and has received favorable comments from Trump, but the available evidence points to JD Vance as the dominant early MAGA-aligned frontrunner and suggests Stefanik may be focused on New York statewide politics rather than a 2028 presidential run. At a market price of 0.75%, the market is already pricing her as a very long-shot candidate. The evidence is too thin to justify a strong buy_yes or buy_no position.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.007,
  "market_probability": 0.0075,
  "edge": -0.0005,
  "confidence": 0.42,
  "reasoning": "Elise Stefanik has some national Republican profile and has received favorable comments from Trump, but the available evidence points to JD Vance as the dominant early MAGA-aligned frontrunner and suggests Stefanik may be focused on New York statewide politics rather than a 2028 presidential run. At a market price of 0.75%, the market is already pricing her as a very long-shot candidate. The evidence is too thin to justify a strong buy_yes or buy_no position.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Trump predicts Rep. Elise Stefanik will be president 'in about 6 years' - Business Insider",
      "url": "https://news.google.com/rss/articles/CBMiowFBVV95cUxOQmxDb2l3WVNhYXN0VlY4S2htMGE1OHF5ZGZZeHExNzNrYlQ5UkZxNHlYdkhZbkI4cWRRN1kzenZocFR0T3pFcGdfOW9MU2UzWE1wb2x1WlNuZ2kxZlVYNmNvNkxlTXRDQlVwZ21yQ2xQVHZ0QnFmZ1ZzeVRpMXJ0dG95NTVOVFhnSWhHdkJ4MmwtY2lfNkJ6eTJJcXF0dC04R0hJ?oc=5",
      "summary": "Trump publicly praised Stefanik and suggested she could become president, which supports her status as a recognizable MAGA-aligned figure."
    },
    {
      "source": "news",
      "title": "Who Might Run for President in 2028? The (Very) Long List. - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMijwFBVV95cUxPMmVkZi1DUlctX3Fuc3Z6TktxTnN0b1BIQ0tzODNuVFlVdnJCRE1EeXpVTkZ6QjZKd1NkRnEybmU4X2dQRGFTMUVRRTEzZkNjVWpaamhwZXRUTGJJalhPbjk1aGtuSlJuQ0ROb0FUcTJOYWFOUHRicWlkRURCOWo0ZE1NcWJnUFVmWHkwZ0lhdw?oc=5",
      "summary": "Stefanik appears relevant enough to be considered within the broader 2028 speculation environment, though this does not imply a strong nomination chance."
    }
  ],
  "opposing_evidence": [
    {
      "source": "news",
      "title": "JD Vance emerges as MAGA front-runner for 2028 as nearly half of Republican voters back him - The Economic Times",
      "url": "https://news...
```

## 70. Will Shimelis Abdisa be the next Prime Minister of Ethiopia?

- Top market ID: `2063133`
- Condition ID: `0xf426c69674c6637f2b458c76d9920faa814d4daa8c308e0b8ba554dda509cb8b`
- YES/NO price: `0.0020` / `0.9980`
- Duration: `51716 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/b114c481-bf08-4738-b27d-03763649ecd8.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `2063133`
- Selected condition: `0xf426c69674c6637f2b458c76d9920faa814d4daa8c308e0b8ba554dda509cb8b`
- Selected question: Will Shimelis Abdisa be the next Prime Minister of Ethiopia?
- Matches top market: `true`

### Search Plan
- Keywords: `Shimelis Abdisa, Prime Minister of Ethiopia, Ethiopia next prime minister, Abiy Ahmed successor, Ethiopian politics, Oromia president, Ethiopia leadership transition`
- Queries:
  - Shimelis Abdisa next Prime Minister of Ethiopia
  - Will Shimelis Abdisa replace Abiy Ahmed
  - Ethiopia next prime minister prediction
  - Shimelis Abdisa Ethiopian politics prime minister
  - Abiy Ahmed successor Shimelis Abdisa

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Shimelis Abdisa next Prime Minister of Ethiopia | 10 | 16 | news:ok(15), reddit:ok(1) |
| Will Shimelis Abdisa replace Abiy Ahmed | 10 | 10 | news:ok(10), reddit:ok(0) |
| Ethiopia next prime minister prediction | 10 | 24 | news:ok(15), reddit:ok(9) |
| Shimelis Abdisa Ethiopian politics prime minister | 10 | 16 | news:ok(15), reddit:ok(1) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Ethiopia: Addis Launches Building of 'Africa's Largest Airport' - allAfrica.com | https://news.google.com/rss/articles/CBMiW0FVX3lxTFBTUEwxbE9LV19CRHo2U09JN3ZFcmNJOXMtbHU0eS0yUExSb25NNGo1NjNKdXlzRnVwZXJPY2VtZVNQbVFRNTBFLXhHcmxuZ3FvMkR5Y180WTJFQW8?oc=5 |
| news | Shimelis Abdisa Elected as Oromia Regional State Deputy President - ENA English | https://news.google.com/rss/articles/CBMiTEFVX3lxTFBwZEF6UzNXWjkwVTQ1Skg1d0NZTXpRVk9aS3RqeTBpMlJNTGN2WXVDRUI4SHhwelpfTWVSNEtfU2s4OFdYM0FhcENGZ0E?oc=5 |
| news | FALSE HEADLINE: This video headline about Oromia President, Shimelis Abdisa being hospitalised, is misleading - PesaChec... | https://news.google.com/rss/articles/CBMiugFBVV95cUxOZ0JaZDFPSkNaSG9qWTQxV1BhUmdaS3NtWnc4b19hVFhTR21WV3hyMktjNWwtcGFOdE5YTnBvalJGZ3JRclByN3pONDRRRXlVeDAtbURJUV9WS3ZSNks5NjFwVnN1cElZaUpVcHNKcy1aRm5LYW5QcF8zX3lLdWxhZ0RBN21CMm80TDdrV0p5ZlVYcHI5VW1EZzI0R3NaQnE4SG5aQngwWUQ5c1ZsRWN3bXFjcTRHX3d2alE?oc=5 |
| news | Ilili Hotel or Reichstag? Shimelis Abdisa’s Speech Mirrors Hitler’s ‘Final Solution’ - Borkena | https://news.google.com/rss/articles/CBMivAFBVV95cUxPdXhoRk9BR3I2YURvWHVaalloOUF6UUxkSDJrRll1UzFzV2RaN3dIRXE3Y0J6Y2JWMU1reFhkcUZjNXRMVnhhdnh0R2FGck82dUQzdTJ0UDk1VTd5amNBLXB5eUJDSXQtS3ZPWm5rbkR1TlVDZlY1NXJsRmZVdmc1ZjVya1Z3ZVVOWVdacmliXzNUajZ6dXZSRGp2SWl3c2RJYXJ1RWVlaVZGMk84R1JxQkZlbHFORXkwUmd5dQ?oc=5 |
| news | Ethiopia • Who's who in the entourage of Takele Uma, Abiy's new Ethio-Djibouti Railway boss - 25/10/2024 - Africa Intell... | https://news.google.com/rss/articles/CBMi-wFBVV95cUxOTThKR2pNdVZqQzR3T1dCLW8ybXhLMldhY2NjdTBoS2Z4UDZVMGZTaGlZQnVjcTFUdnJ2N0JubGZaSUltRG5TdmtlZGlENVF4RHlmTXNtOHgtQXdXNzVlNzc2RngwMUVGb1MyX0NyUzh1ZS11Tmt0LTFXSlN3Q0Fsd1Nsc3E3WUJNczBNT1RnVGgyM0FyNndxbnIxWWlLaDVhSEFHcE1PZDVXdEZqZUtFckNkQnppQjg2TkdqcDFzTURicWtOOWl6LTRPYTJqMi1OVG5qWnVQd2ZqazZhVzFYNkVvMVJkZHRhUzJIcXZ6R3BLMFpRTkVWWUFFTQ?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0050`
- Confidence: `0.2200`
- Edge: `0.0030`
- Reasoning: Shimelis Abdisa is a senior Oromia-region Prosperity Party figure and ally within Ethiopia's ruling structure, so the outcome is not impossible. However, the provided evidence contains no credible sign of an imminent succession, resignation, removal, or formal positioning of Shimelis as Abiy Ahmed's successor. Most items either show Abiy continuing to act as prime minister, discuss unrelated Ethiopian politics, or are opinion/prediction-market content. The true probability is likely very low and only slightly above the market's 0.2%, but evidence quality is weak, so no_trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.005,
  "market_probability": 0.002,
  "edge": 0.003,
  "confidence": 0.22,
  "reasoning": "Shimelis Abdisa is a senior Oromia-region Prosperity Party figure and ally within Ethiopia's ruling structure, so the outcome is not impossible. However, the provided evidence contains no credible sign of an imminent succession, resignation, removal, or formal positioning of Shimelis as Abiy Ahmed's successor. Most items either show Abiy continuing to act as prime minister, discuss unrelated Ethiopian politics, or are opinion/prediction-market content. The true probability is likely very low and only slightly above the market's 0.2%, but evidence quality is weak, so no_trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Shimelis Abdisa Elected as Oromia Regional State Deputy President",
      "url": "https://news.google.com/rss/articles/CBMiTEFVX3lxTFBwZEF6UzNXWjkwVTQ1Skg1d0NZTXpRVk9aS3RqeTBpMlJNTGN2WXVDRUI4SHhwelpfTWVSNEtfU2s4OFdYM0FhcENGZ0E?oc=5",
      "summary": "Shows Shimelis Abdisa holding senior regional office in Oromia, an important political base within Ethiopia's ruling coalition."
    },
    {
      "source": "news",
      "title": "Oromia Picks New, De Facto President",
      "url": "https://news.google.com/rss/articles/CBMiU0FVX3lxTE9FQWY4amZJbW1XVGVOWl94OXN6SzYtbE92RUFTLWNDOUZUS043SG9zWnk0dWZxWDF3ZXVORWVMdjlXOUtfQldTMlJHS1N4UUttYWJF?oc=5",
      "summary": "Indicates Shimelis has been a major power-holder in Oromia, which gives him some national relevance."
    },
    {
      "source": "news",
      "title": "Abiy Ahmed and Shimelis Abdisa Can Not Be Behind the EOC Crisis",
      "url": "https://news.google.com/rss/articles/CBMimwFBVV95cUxPVkUtbVNvWkxPeU9NRXAwVHhpNlI0R2RQX2xfSC1kVnVDUWQ4LXAyNUZTdXBmZG9rNl80MHJDZkVFd3F0RC1EZ0tmNkNjVlNYZVJDWGJZQldpLXpnZHFHXzlXUVFWbXZFbjQzRWpCZ1h2MXFlemZBaWE3MkdlcU5ESFp1T0EwVk1NSEZNVk1ja2FvSlNmMHNmWkZJbw?oc=5",
      "summary": "Mentions Shimel...
```

## 71. Will Adanech Abiebie be the next Prime Minister of Ethiopia?

- Top market ID: `2063134`
- Condition ID: `0x7d0aaf81bbd3fd73b6a1651cce08a452c0cbf9c0cbb4520ce0f981065b639d88`
- YES/NO price: `0.0040` / `0.9960`
- Duration: `53153 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/92f4e081-b659-4b2d-9d45-4241ea805924.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `2063134`
- Selected condition: `0x7d0aaf81bbd3fd73b6a1651cce08a452c0cbf9c0cbb4520ce0f981065b639d88`
- Selected question: Will Adanech Abiebie be the next Prime Minister of Ethiopia?
- Matches top market: `true`

### Search Plan
- Keywords: `Adanech Abiebie, Prime Minister of Ethiopia, Ethiopia next prime minister, Ethiopian politics, Abiy Ahmed successor, Ethiopia leadership transition`
- Queries:
  - Adanech Abiebie next Prime Minister of Ethiopia
  - Will Adanech Abiebie replace Abiy Ahmed
  - Ethiopia next prime minister candidates Adanech Abiebie
  - Adanech Abiebie political future Ethiopia
  - Ethiopia leadership transition prime minister Abiy Ahmed successor

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Adanech Abiebie next Prime Minister of Ethiopia | 10 | 15 | news:ok(15), reddit:ok(0) |
| Will Adanech Abiebie replace Abiy Ahmed | 10 | 10 | news:ok(10), reddit:ok(0) |
| Ethiopia next prime minister candidates Adanech Abiebie | 10 | 10 | news:ok(10), reddit:ok(0) |
| Adanech Abiebie political future Ethiopia | 10 | 12 | news:ok(12), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Master Abinet Kebede Sets an Example for Ethiopia’s Next Generation of Philanthropic Youth-Mayor Adanech Abiebie - አዲስ ሚ... | https://news.google.com/rss/articles/CBMi1AFBVV95cUxPQWdmVkxBZElqUGcyaG1oMUM2VjVXbEk3T201eWxRNmIwNTZtbElBR0RuN1FIYk9PbEFWdF9CTVdPVzktcHZiVHRvVlFERzdUSzFCQzNYcE56UHlCa2k4X3BwLVkweUdwZmdUOV9aS2FhbkRlUG8yQW1TVlhhSWpVQl9EM1JDOGJCWWVXbnE1T0VndFJqM0tzTjR3OEMyMzJhTTNyV01rWVhSN2lBYVREbWljM25qbnh3Z2JTSGRWZ0RBRTRuVVNNNG4yaWdCV0NueGFHcQ?oc=5 |
| news | US-Iran Talks: Betting on Diplomacy - StartupHub.ai | https://news.google.com/rss/articles/CBMilwFBVV95cUxQVVA5VFNhSFZNSVhESk9VS2V3S0daRTFqVVVhRnl4SzJOaTg1dFlNVnlOY3lkd2lnRk96dUxmU3BZVmFmTEx0cVF6VTJNWlpnQXl2alNEWnZ4SUhXd0stZlBwbmdVal9xYmNldWYwYTRGM2x6am1XMWxHc0syQi1xY2Z1LXVmUTlsUmhURXRqNmIyZFpXM0p3?oc=5 |
| news | Polymarket Volume Surges on Geopolitics - StartupHub.ai | https://news.google.com/rss/articles/CBMingFBVV95cUxQUGVYY1VPTXBVbTJ0SHRfc01NNG5sMVd6cDhQTV9MNGZiRXRtcFdMRW1lUFNobE1CeVdoUnU2N0dxZkJyZ0xnV2Q1WktqRU50aU5lTFZRYUpRNlNUbWxBSlk3RW54clZSaTZtVmhfcGk5N2NJWXVjandrRkJaTWxpMGtfTjNhamplYXR1VElvQVYxWHk0T2dlT1hYNmZyZw?oc=5 |
| news | The bulldozer methods of Adanech Abiebie, the mayor remodelling Addis - The Africa Report | https://news.google.com/rss/articles/CBMirAFBVV95cUxPLVFhdUpRSUFwbFAzbDdna1MxdTFZN2lOMlVON0x4SWVtTXI5MkhyWnd3TGFFa0NRbWllc0I5YWVDenhWSWVpd3RZV0ttRmpPNzdCYlFJMTMybDV4R3gwREpDRHVWNW1zdDJkRXA5ZlloVmViVVo4bjNMcHo4TDM4bmlua3FWYmJ3ZHdQR1lvY3hzQ0ItQTVNaVlpZHA2N3ZBUlJCSlhjckFWWjhF?oc=5 |
| news | Hormuz Traffic Predictions Draw Millions - StartupHub.ai | https://news.google.com/rss/articles/CBMinwFBVV95cUxQbzlVSUJqdy1zblRjcVlrVHluUEtKZHAtY195azUzNHYyTmVCd2w3LWJrRUpHejNmaXdfblhOUXVoV3ZXV0xpeThHV1d0NGVwZUFHSFlUYVdnVzhvcTJ0RnZNLXBhWWctRzJQRkdjTndMenhHdTNmLUtpRkRUdXc1bkVZN21wSFY3Sk5iQm15bWxTS3N5N1d4ZGE0d09namM?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0030`
- Confidence: `0.4200`
- Edge: `-0.0010`
- Reasoning: The evidence shows Adanech Abiebie is a prominent Prosperity Party official and Addis Ababa mayor, but it does not show signs that she is being positioned as Ethiopia's next prime minister. Current PM Abiy Ahmed remains active and publicly central in national politics, and the cited coverage mainly concerns municipal governance, Addis Ababa development, and ceremonial/policy statements by the mayor. A transition to prime minister would likely depend on ruling-party leadership dynamics and parliamentary control, for which the provided evidence gives little support. The market price is already extremely low, and the available evidence is too weak for a trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.003,
  "market_probability": 0.004,
  "edge": -0.001,
  "confidence": 0.42,
  "reasoning": "The evidence shows Adanech Abiebie is a prominent Prosperity Party official and Addis Ababa mayor, but it does not show signs that she is being positioned as Ethiopia's next prime minister. Current PM Abiy Ahmed remains active and publicly central in national politics, and the cited coverage mainly concerns municipal governance, Addis Ababa development, and ceremonial/policy statements by the mayor. A transition to prime minister would likely depend on ruling-party leadership dynamics and parliamentary control, for which the provided evidence gives little support. The market price is already extremely low, and the available evidence is too weak for a trade.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "#News Alert: #AddisAbeba City Council elects Adanech Abiebie as mayor",
      "url": "https://news.google.com/rss/articles/CBMi3wFBVV95cUxNc2lMa0NROXppNGlIQ3JmSWEzc2V2OXB2UHZ1eU9sM1h5RHE2TGFIM0FiRjFScTItdUVRRXlocHVhdEJ1dlpFWExMWTZjYzFBQXhSRkdUcVBWN01WRXNCNGtFMGxGYnd2QjhWTDhPeDVpRmJfOGtCZHVKWlhzT0s3WDYwbzNtVEVpZUkzU040U1lJbzRucFlYWXB2UVVZUUlfd1N2bmRGWmdndVV2cXFfTm0zcGVjZV9DMWtkNk9abktGQVktQjBEMjBVWFFRdjVScThSdVlSVUNJVEdZSlVj?oc=5",
      "summary": "Adanech Abiebie was elected mayor of Addis Ababa after serving as deputy mayor, confirming she holds a significant political office."
    },
    {
      "source": "news",
      "title": "Mayor Adanech Abiebie Forms New Cabinet",
      "url": "https://news.google.com/rss/articles/CBMilwFBVV95cUxPY0xtM3JIVkZMU0xzMDJOeXc5ZVVvUjdPS1QzSjFId3pXa3g5c0ZTQzgxdXR0T0E5Z0t1cFlhajJ6cWlwQ19vMlFTcHNSenlFcXlBTllYaFU1TmJWcG9zVl8zUVk2VWI3Y3F2TW1OR3lxc21pVEpyeE1tVE1pQlNrOF9hRGU0a0VyU0hVcUo0LURCNEVpakk0?oc=5",
      "summary": "Coverage of Adanech forming a city cabinet indicates institutional authority and continued relevance within Addis Ababa governance."
    },
    {
      "so...
```

## 72. Will Jared Polis win the 2028 Democratic presidential nomination?

- Top market ID: `559674`
- Condition ID: `0x8fbcb151e2c988df5a43abb02298014b7daf34c008f3eed9188dd16a2a19bec1`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `89151 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/f04d7a5c-0065-4e72-8f8a-4740223a3908.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559674`
- Selected condition: `0x8fbcb151e2c988df5a43abb02298014b7daf34c008f3eed9188dd16a2a19bec1`
- Selected question: Will Jared Polis win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Jared Polis, 2028 Democratic presidential nomination, 2028 Democratic primary, Democratic presidential nominee 2028, Polis 2028 presidential campaign`
- Queries:
  - Jared Polis 2028 Democratic presidential nomination
  - Will Jared Polis run for president in 2028
  - 2028 Democratic presidential primary Jared Polis odds
  - Democratic nominee 2028 Jared Polis prediction market
  - Jared Polis 2028 presidential campaign news

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Jared Polis 2028 Democratic presidential nomination | 10 | 21 | news:ok(15), reddit:ok(11) |
| Will Jared Polis run for president in 2028 | 10 | 26 | news:ok(15), reddit:ok(20) |
| 2028 Democratic presidential primary Jared Polis odds | 10 | 16 | news:ok(15), reddit:ok(1) |
| Democratic nominee 2028 Jared Polis prediction market | 10 | 11 | news:ok(9), reddit:ok(2) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| reddit | Who do you support in 2028? | https://www.reddit.com/r/JoeBiden/comments/18vg2y1/who_do_you_support_in_2028/ |
| news | A way-too-early look at 2028 Colorado Democratic presidential primary - The Coloradoan | https://news.google.com/rss/articles/CBMirgFBVV95cUxQMkNEcUFCYWpDZnBvWFZ0YjJrbm51Ylg2ZVpvVmk5VWJkbzdPZVA4dWNLdk5tV1NZVjNaRXVwWlViLWVKQ2NlV0ctNG0tTExtMDlhVS1kTTFFb2Q2cW91LWZxbzFsNVZsaGkzTzJ6VEh2SzZSRFF3TTBiZHlwc2lZMFpvdERvX1V3ZEFfb0pidVcwUHc5NWNzd1lhQ091bmFzMG9YaDdwMW1jMEJLM0E?oc=5 |
| news | Your 2028 Democratic Presidential Contenders! - The Liberal Patriot | https://news.google.com/rss/articles/CBMidEFVX3lxTE51MWYwbHI0ejlVQ1l6SERfTTJ3UnI2WVFvMXJoT0xfeDByQjVielBNVWZqLUd1N19ReHdoc2Z1d2Z1SVQxby1FbF9PTVZtSm14dXRRQ2hILWU0QWFFY0hSZWZwWDlEeFNrRUxIUGlEdFNZdXZB?oc=5 |
| reddit | CentennialElections' 2028 Democratic Candidate Tier List (As of May 2025) | https://www.reddit.com/r/thespinroom/comments/1kice8q/centennialelections_2028_democratic_candidate/ |
| reddit | Ranking the Democrats: Here’s who the party could nominate next as president (The Hill) - AOC is on the list. | https://www.reddit.com/r/VaushV/comments/1h3b9wq/ranking_the_democrats_heres_who_the_party_could/ |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0100`
- Confidence: `0.2500`
- Edge: `0.0025`
- Reasoning: Jared Polis is a plausible but long-shot 2028 Democratic contender: he is a sitting Democratic governor with a national profile, but the evidence provided is mostly broad speculation about the 2028 field rather than concrete signs of a Polis campaign, strong polling, endorsements, fundraising, or media momentum. The market price of 0.75% is low but not obviously wrong for a non-top-tier candidate in a large, uncertain field. Estimated fair probability is around 1%, giving only a small positive edge with low confidence, so no trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.01,
  "market_probability": 0.0075,
  "edge": 0.0025,
  "confidence": 0.25,
  "reasoning": "Jared Polis is a plausible but long-shot 2028 Democratic contender: he is a sitting Democratic governor with a national profile, but the evidence provided is mostly broad speculation about the 2028 field rather than concrete signs of a Polis campaign, strong polling, endorsements, fundraising, or media momentum. The market price of 0.75% is low but not obviously wrong for a non-top-tier candidate in a large, uncertain field. Estimated fair probability is around 1%, giving only a small positive edge with low confidence, so no trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Democratic governors take on Trump – with an eye to 2028",
      "url": "https://news.google.com/rss/articles/CBMijwFBVV95cUxOYVlzOWM0RWlKY0JjcFpmRWRFNW5TTTlsdEZTTHFoZDBjWlZDQ3prWGxiQ1pxR3RYY0NCdW9VQjVlV3ZaMUtia2JnRXZJX05QaG5CMUs3bXhGbFBnTTRjQ3lVRlpIdXBJWlhjUlpvZWk2cGUtdXVsRGFhSkxVVjl1N0JEQS1NLXVYWXJoWExJMNIBqAFBVV95cUxOS0pGLWtKU0JtQXh1M3diX1pzampFN3h6eTJFSngtYkl2TFZuZEtEc3hFZEhSZmhvRUxQcDBtaEgxSkdBdHh2V3Eya2V2Z3pWdXZENFZrN2p5VFA5Z0Z6aDZHV3FPQm9kNUFVU1JTQnlHZXRvSjdDRVB6Ri00QmhKRXo5cUl2Wmc1YW5YUXJ2TXNWbmxVWlBub2ptMEhieU9YNm1nZm9BSks?oc=5",
      "summary": "Democratic governors are being discussed as possible 2028 contenders, a category that could include Polis."
    },
    {
      "source": "news",
      "title": "Who Might Run for President in 2028? The (Very) Long List.",
      "url": "https://news.google.com/rss/articles/CBMijwFBVV95cUxPMmVkZi1DUlctX3Fuc3Z6TktxTnN0b1BIQ0tzODNuVFlVdnJCRE1EeXpVTkZ6QjZKd1NkRnEybmU4X2dQRGFTMUVRRTEzZkNjVWpaamhwZXRUTGJJalhPbjk1aGtuSlJuQ0ROb0FUcTJOYWFOUHRicWlkRURCOWo0ZE1NcWJnUFVmWHkwZ0lhdw?oc=5",
      "summary": "The 2028 Democratic field is described as broad and unsettled, leaving room for lesser-known candidates to emerge."
    },
    {
      "source": "news",
      "title": "Denver i...
```

## 73. Will Gavin Newsom win the 2028 Democratic presidential nomination?

- Top market ID: `559652`
- Condition ID: `0x0f49db97f71c68b1e42a6d16e3de93d85dbf7d4148e3f018eb79e88554be9f75`
- YES/NO price: `0.2045` / `0.7955`
- Duration: `91364 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/48516b21-ff40-4e1a-8cd0-84a85e858f1b.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559652`
- Selected condition: `0x0f49db97f71c68b1e42a6d16e3de93d85dbf7d4148e3f018eb79e88554be9f75`
- Selected question: Will Gavin Newsom win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Gavin Newsom, 2028 Democratic presidential nomination, Democratic primary 2028, 2028 U.S. presidential election, Democratic nominee`
- Queries:
  - Gavin Newsom 2028 Democratic presidential nomination odds
  - 2028 Democratic primary prediction market Gavin Newsom
  - Gavin Newsom Democratic nominee 2028 betting odds
  - 2028 Democratic presidential nominee prediction market
  - Will Gavin Newsom run for president in 2028

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Gavin Newsom 2028 Democratic presidential nomination odds | 10 | 16 | news:ok(15), reddit:ok(1) |
| 2028 Democratic primary prediction market Gavin Newsom | 10 | 17 | news:ok(17), reddit:ok(0) |
| Gavin Newsom Democratic nominee 2028 betting odds | 10 | 16 | news:ok(15), reddit:ok(1) |
| 2028 Democratic presidential nominee prediction market | 10 | 17 | news:ok(15), reddit:ok(2) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Democratic Presidential Nominee Odds for 2028 - Federal News Network | https://news.google.com/rss/articles/CBMiiAFBVV95cUxPbUZ3RVgyVnY4eDhtVWZsUy1BU2QtTEE0U1FhZUFNaTBYOVpOSnN0LXpmYVFEODlXdF9lS2J0UWFmY1ZucWpveWJwSlhuNG1CZERsaVhYVUwwLWFrNlRHbzlZbGlsS19ya1J0eDJuVEhWalBEb0dxYi04NWpBYXVBekZWa25TU1dB?oc=5 |
| news | 2028 Democratic Presidential Primary: Latest Polls - The New York Times | https://news.google.com/rss/articles/CBMijwFBVV95cUxPSUg2TUVZbERhNXlwUVNleEdVNkg5Q1ZLeGlCdzFtREVyYk5LNTF1b3QyNmFkZ1hRVGttMWM0SGczeXFLRU5OMWFNZHU2eXNtdml4NzRza2Vtd1Q4YWw0aUlvOWdOdTJoalhyWmpPNm1ZOEhaRnVtaGlWclo2U3NleWxBVjJNY29ocHB5ZTJfWQ?oc=5 |
| news | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| news | AOC Presidential Chances After JD Vance Makes 2028 Prediction - Newsweek | https://news.google.com/rss/articles/CBMiiwFBVV95cUxNTmU4el9lbUpfYktmaHdpN1pfRVpOYll3TWplT0s1WF9kU0d1Ylh2a19NU1I0ck51N2NEc2UwdjRRamowZXBUbE5pOWxtaVdfLXFHdHZUZEloNFJmWm9vazA0WDJtTXg3OFBkZ2t0NXF4bmZMMWVpcEgyZUpUTDhZTGozLVhsRGVMdkJB?oc=5 |
| news | 2028 Democratic Presidential Nominee Odds & Prediction Markets - Covers.com | https://news.google.com/rss/articles/CBMijwFBVV95cUxQU1huWWQwTnJrdzRPQW9USGF4SEpiN0t1VHlMU1AteHVUU085bHZrelFRNXNacFJnVUpvakI3TXJDTGwxTUZxbUtrWUxsRFNJYkV4cEJsZ3ZUSGE1VDJpM2NoLWVheW5FZHRsanJtX1JrV3g2SFNHajV6MDF5OHNtb3M4ZFJfSzBTbTdzVHY1bw?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.1700`
- Confidence: `0.3400`
- Edge: `-0.0345`
- Reasoning: Newsom remains one of the most plausible 2028 Democratic nominees, likely helped by name recognition, California governorship, national media presence, and continued inclusion near the top of early polls and prediction-market lists. However, the market price around 20% appears somewhat high for a nomination contest more than two years away with a very crowded field, no declared candidates, and evidence that his early momentum may be fading. The evidence is mostly secondary coverage of polls and odds rather than decisive campaign developments, so the best action is no_trade despite a modest lean against the current YES price.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.17,
  "market_probability": 0.2045,
  "edge": -0.0345,
  "confidence": 0.34,
  "reasoning": "Newsom remains one of the most plausible 2028 Democratic nominees, likely helped by name recognition, California governorship, national media presence, and continued inclusion near the top of early polls and prediction-market lists. However, the market price around 20% appears somewhat high for a nomination contest more than two years away with a very crowded field, no declared candidates, and evidence that his early momentum may be fading. The evidence is mostly secondary coverage of polls and odds rather than decisive campaign developments, so the best action is no_trade despite a modest lean against the current YES price.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Who Will Be the 2028 Democratic Presidential Nominee? - Statista",
      "url": "https://news.google.com/rss/articles/CBMigwFBVV95cUxQY2ZfY0lta3RmbVB5RmZBUkR2eUd3dWxCWnNhdnBfXzVKV2lJaDVpZHU4VUVDeEZPLTQxT3pINkI5UmlRN2ZmalFPeWdPZF9wdmF4ZFVEb0xxcjZTZGg3NW5ubjBtV0ZfcnFXYTJqLVRYekF5Q0RuTHZEV3RKS3dJX1VMZ9IBiAFBVV95cUxPMG9KejZmU3hlOXl0TmMyVkFBMUZaT3doQjZEWHRMWUVkV0pxd0pNNENObldDdjAtMDJZS1FfRUZjOGxNcE9ZeXUxb3lJcEFWMlFjWEhLSERveFJ1YkR3c2p5bno5UTJWaWNTUmFabE5wNk02aWtLVGpaVW5Oa0lHZjFVblpsdUpD?oc=5",
      "summary": "Statista tracking of the 2028 Democratic nomination suggests Newsom is among the prominent potential nominees, supporting his viability."
    },
    {
      "source": "news",
      "title": "2028 Democratic Presidential Primary: Latest Polls - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMijwFBVV95cUxPSUg2TUVZbERhNXlwUVNleEdVNkg5Q1ZLeGlCdzFtREVyYk5LNTF1b3QyNmFkZ1hRVGttMWM0SGczeXFLRU5OMWFNZHU2eXNtdml4NzRza2Vtd1Q4YWw0aUlvOWdOdTJoalhyWmpPNm1ZOEhaRnVtaGlWclo2U3NleWxBVjJNY29ocHB5ZTJfWQ?oc=5",
      "summary": "Latest polling coverage indicates the 2028 Democratic primary is already being measured, and Newsom is...
```

## 74. Will Glenn Youngkin win the 2028 US Presidential Election?

- Top market ID: `561238`
- Condition ID: `0xc4435df23facee8c4cd86090310c7835c2a0425646b2588b0a02e67fa42f444e`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `56409 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/03bf8fbb-12a2-4239-ba09-e4c3c7197a69.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561238`
- Selected condition: `0xc4435df23facee8c4cd86090310c7835c2a0425646b2588b0a02e67fa42f444e`
- Selected question: Will Glenn Youngkin win the 2028 US Presidential Election?
- Matches top market: `true`

### Search Plan
- Keywords: `Glenn Youngkin, 2028 US Presidential Election, Republican nominee 2028, US presidential election 2028, Youngkin 2028 campaign`
- Queries:
  - Glenn Youngkin 2028 presidential election
  - Will Glenn Youngkin run for president in 2028
  - Glenn Youngkin 2028 Republican nominee odds
  - 2028 US presidential election Glenn Youngkin
  - Glenn Youngkin presidential campaign 2028

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Glenn Youngkin 2028 presidential election | 10 | 32 | news:ok(15), reddit:ok(20) |
| Will Glenn Youngkin run for president in 2028 | 10 | 30 | news:ok(15), reddit:ok(17) |
| Glenn Youngkin 2028 Republican nominee odds | 10 | 16 | news:ok(15), reddit:ok(1) |
| 2028 US presidential election Glenn Youngkin | 10 | 24 | news:ok(15), reddit:ok(10) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| reddit | According to a recent interview, Trump isn’t set on JD Vance being his successor for the 2028 election. If it’s not him,... | https://www.reddit.com/r/thespinroom/comments/1imkx4n/according_to_a_recent_interview_trump_isnt_set_on/ |
| news | Beyond Vance: Glenn Youngkin, Steve Bannon, John McEntee Among 2028 GOP Rivals, Report Says - Yahoo | https://news.google.com/rss/articles/CBMijAFBVV95cUxQaVgyNEZXQjBfaXAyd2RMTEs5YVo1SmV3OGtMbG1USTkyeXRZZVBRTVA3SWtNT1VhT1JPd2ZPbHJfanB1dlBiUGdKMTlJY2dYbWhVdnAxOWZ6YkU3MkY1Ym9MeXU1ZEpuNHQxaFVtOXBVak9MRDEwRmNQUTdjYkd4WXFsemc4a1FQdjc1ZQ?oc=5 |
| news | Is Gov. Youngkin eyeing a 2028 presidential run? - WAVY.com | https://news.google.com/rss/articles/CBMiogFBVV95cUxPWEdFV1I5amZwSWlNdlRYbjhseFZmdE13TGhIcTNpbTVKZ2ZUTGdZVlpjdzd6Mm5LSXBVWE9uT0ZWSHhoMW9aTE1WNlZ0VnhtcTl0LXpEMjl6Yl9POEpZQWJmQ0tLb1c0Ym94SW5HbFBSdkhZWWgxLW5sLUpJU0pRck82YnRhWmM0NTdEc19rN2Q4YWJSdDRaM1RBaGI0R1hndHfSAacBQVVfeXFMUDh5dFN1M0FjMmlSRHAzVFlicEk3Y0tuV09ESi1qcExDNG5oYXVpVlpDTkFabGxYZmFBT1F2R2pOUmE4d2UxYWFfVzdLQmdPRnZDSXBvZmV5cTI5SXlEUUFpR1BhOXRiZ29veDN6dEN4NEtqX1dYZ1pwa3NNVTRGUUZRWnhYMjlHelVsalZDdG4wQUtfZ2o1SlREWXUtYk9WUlhyUGxMOGs?oc=5 |
| reddit | FWI: Nikki Haley is elected president in 2032, becoming the first female Republican President of the United States. | https://www.reddit.com/r/FutureWhatIf/comments/1gawbag/fwi_nikki_haley_is_elected_president_in_2032/ |
| reddit | The 2028 United States presidential election (American Third Republic #10) (writeup in comments!) | https://www.reddit.com/r/u_giancarlo-w/comments/1apmb5m/the_2028_united_states_presidential_election/ |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0040`
- Confidence: `0.4200`
- Edge: `-0.0035`
- Reasoning: Youngkin is a plausible long-list 2028 Republican figure, but the current evidence points away from him being a serious leading contender: he has publicly backed JD Vance, Vance is described as the runaway GOP frontrunner, and Youngkin appears more often as a potential future-positioning figure than as an active top-tier candidate. Because the election is still far away and the market price is already very low, the estimated negative edge versus YES is small and not strong enough for an actionable trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.004,
  "market_probability": 0.0075,
  "edge": -0.0035,
  "confidence": 0.42,
  "reasoning": "Youngkin is a plausible long-list 2028 Republican figure, but the current evidence points away from him being a serious leading contender: he has publicly backed JD Vance, Vance is described as the runaway GOP frontrunner, and Youngkin appears more often as a potential future-positioning figure than as an active top-tier candidate. Because the election is still far away and the market price is already very low, the estimated negative edge versus YES is small and not strong enough for an actionable trade.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Beyond Vance: Glenn Youngkin, Steve Bannon, John McEntee Among 2028 GOP Rivals, Report Says",
      "url": "https://news.google.com/rss/articles/CBMijAFBVV95cUxQaVgyNEZXQjBfaXAyd2RMTEs5YVo1SmV3OGtMbG1USTkyeXRZZVBRTVA3SWtNT1VhT1JPd2ZPbHJfanB1dlBiUGdKMTlJY2dYbWhVdnAxOWZ6YkU3MkY1Ym9MeXU1ZEpuNHQxaFVtOXBVak9MRDEwRmNQUTdjYkd4WXFsemc4a1FQdjc1ZQ?oc=5",
      "summary": "Youngkin is mentioned among possible 2028 GOP rivals, indicating he remains on some speculative candidate lists."
    },
    {
      "source": "news",
      "title": "Glenn Youngkin positions himself for future with Vance endorsement",
      "url": "https://news.google.com/rss/articles/CBMioAFBVV95cUxNZjR1UmFySl83U2tPbVJFRHdPZ1E4Z2xHN0NHYTFpRTNyNWppNEJrcWNtVVZCRjNLazN1WmJNSEdrSi16N1p6NUUxVzlKWmN2LWVBOHNrRDh6N0tLZVJXNnZnNXNzWi1XOUNpWllwS2kxTTJGbEJUNVdpQzRpQjd5enh1eWRLY2RQVmo0OUZmT2I1VFZGZlY4TU1YOURvRU5X?oc=5",
      "summary": "The Washington Examiner frames Youngkin's Vance endorsement as positioning for a future role, suggesting he still has national ambitions or relevance."
    },
    {
      "source": "news",
      "title": "Virginia Gov. Glenn Youngkin speaks in Iowa on education, 2021 election win",
      "url": "https://news.google.com/rss/articles/CBMiuAFBVV95cUxPWVZEWUYyVGJLYXJsRURhVjlWOHAz...
```

## 75. Will Michelle Obama win the 2028 Democratic presidential nomination?

- Top market ID: `559667`
- Condition ID: `0x3e218c99a1335641b3a5ee6c887521d19b0c28fddd6b99c254a07968e35c0b1b`
- YES/NO price: `0.0115` / `0.9885`
- Duration: `125250 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/7a7bc9cd-eb5d-4251-8e6c-f500afd3ea45.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559667`
- Selected condition: `0x3e218c99a1335641b3a5ee6c887521d19b0c28fddd6b99c254a07968e35c0b1b`
- Selected question: Will Michelle Obama win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Michelle Obama, 2028 Democratic presidential nomination, 2028 Democratic nominee, Democratic Party primary 2028, US presidential election 2028`
- Queries:
  - Michelle Obama 2028 Democratic presidential nomination
  - Michelle Obama 2028 Democratic nominee odds
  - 2028 Democratic presidential primary Michelle Obama
  - Michelle Obama running for president 2028
  - 2028 Democratic presidential nomination candidates

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Michelle Obama 2028 Democratic presidential nomination | 10 | 20 | news:ok(15), reddit:ok(5) |
| Michelle Obama 2028 Democratic nominee odds | 10 | 17 | news:ok(15), reddit:ok(2) |
| 2028 Democratic presidential primary Michelle Obama | 10 | 20 | news:ok(15), reddit:ok(5) |
| Michelle Obama running for president 2028 | 10 | 32 | news:ok(15), reddit:ok(20) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| reddit | [EVENT] US Presidential Primaries, 2032 | https://www.reddit.com/r/GlobalPowers/comments/agdrau/event_us_presidential_primaries_2032/ |
| news | A way-too-early look at 2028 Colorado Democratic presidential primary - The Coloradoan | https://news.google.com/rss/articles/CBMirgFBVV95cUxQMkNEcUFCYWpDZnBvWFZ0YjJrbm51Ylg2ZVpvVmk5VWJkbzdPZVA4dWNLdk5tV1NZVjNaRXVwWlViLWVKQ2NlV0ctNG0tTExtMDlhVS1kTTFFb2Q2cW91LWZxbzFsNVZsaGkzTzJ6VEh2SzZSRFF3TTBiZHlwc2lZMFpvdERvX1V3ZEFfb0pidVcwUHc5NWNzd1lhQ091bmFzMG9YaDdwMW1jMEJLM0E?oc=5 |
| news | Analysis \| Ranking the 2028 Democratic presidential contenders - The Washington Post | https://news.google.com/rss/articles/CBMilAFBVV95cUxQd0M0Y2tkRC1uQUNRaWZLMUtlX3FwV1VyTDhlZmdIbEduZnMtMWxDTkRwMWk3bWJDczdUM01XSGpTU2FEbWRLZ2RKMXhnSmppTDUwOGY4MWdNemNXOHpxVHpmWEZINDk4YXJucTROX1RYY01SMXhwYlgzc1h1aWYta0pRSW51ZXFjMU5XRmw1SFNsYzVm?oc=5 |
| news | 2028 Democratic Presidential Nominee Odds & Predictions - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxONVB6UnBBdFFvbV9OX0dhMER5VHNLa1B5ZHlxdnphY2hEWGtLclU5d1BJTGthVkJDVHBhcktNRWJMcHp2SXFFak1oR2U1UUN4N2Nua1I0X21pVVJ2YlpVcG82QnNmS3VpM1VQc3dnVmtlUmZpY3lHYjZuVG1yQm1hYktsMA?oc=5 |
| reddit | CentennialElections' 2028 Democratic Candidate Tier List (As of May 2025) | https://www.reddit.com/r/thespinroom/comments/1kice8q/centennialelections_2028_democratic_candidate/ |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0060`
- Confidence: `0.5800`
- Edge: `-0.0055`
- Reasoning: Michelle Obama remains a speculative, name-recognition candidate rather than an active 2028 contender. Some early polling/odds coverage treats her as a top-tier or notable hypothetical option, but there is no evidence she is preparing to run, and she has repeatedly signaled reluctance toward electoral politics. Winning the nomination requires both entering the race and defeating a likely large field of sitting governors, senators, and former Biden/Harris administration figures. The market price of 1.15% is low but still appears slightly above my estimate; however, given the long time horizon and weak evidence, no_trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.006,
  "market_probability": 0.0115,
  "edge": -0.0055,
  "confidence": 0.58,
  "reasoning": "Michelle Obama remains a speculative, name-recognition candidate rather than an active 2028 contender. Some early polling/odds coverage treats her as a top-tier or notable hypothetical option, but there is no evidence she is preparing to run, and she has repeatedly signaled reluctance toward electoral politics. Winning the nomination requires both entering the race and defeating a likely large field of sitting governors, senators, and former Biden/Harris administration figures. The market price of 1.15% is low but still appears slightly above my estimate; however, given the long time horizon and weak evidence, no_trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Surprise name emerges as top-tier, ‘standout’ candidate along with Newsom in 2028 Dem presidential race - SILive.com",
      "url": "https://news.google.com/rss/articles/CBMi3gFBVV95cUxORS0xajBOdEtxbGNXaERVWWFwQmZrdVRYd2s1N2NXQWluNDdEZlYwZlFsbzRoZjNaZ01HQmxvQkk2Ui1WV1pjcFpCc1BtWDQwRTdjUGpJTU1uNENEd3hXYmNjWC1fUDFlejRjY0lKcmVmdGtBbGVoQ3o0dUpQaEJZV3M5NWtBXzF4NWZIa1gySGo3MnJmaEJjTEF6LVBBNEE3RlRpQk02UWtWUGZTTG5qU2xSR1hDb0tva1g2VDlLamNUdU9EOGJLRVhzNmFRRnV0MjQ4S2R1S1hzbUw5V0HSAfIBQVVfeXFMTUlDVzFEaE1EUHh3aUQ0SEVma1RKbElxamVreXh1Mzh3OFVEVk9nQkc4V0JvOFVrNnJ1bjNtWDliQUE2QjF0SlAzSUh6eHJ5bWVhbldZM014dTNGWnBqVHJzTGctWndTTklQMDhQVGpWR2xEd3EyTXdMZHNGS01XbDNON3FJdG5wU2dET1FoMWJWczZfWW92Ti1RV2VLanl1VWdpRFdCTll6aDY5WndQaDA2UG1SWlJXampfWEI0Vk1XTU10X0RIZlRtSlpNNXpDUWhMMG13eGp4V0JFWG53dENRVXlrbW4tRVdBdDdFNFR3Z3c?oc=5",
      "summary": "Reports that a surprise name is emerging as a top-tier or standout 2028 Democratic possibility, suggesting Michelle Obama may still draw attention in hypothetical early polls."
    },
    {
      "source": "news",
      "title": "Could Michelle Obama run for US president in 2028? - The Straits Times",
      "url": "h...
```

## 76. Will Frank Donovan be the leader of Venezuela end of 2026?

- Top market ID: `1105752`
- Condition ID: `0x8063a2c9fa21c4a1470b33fee132d6d61fb5b7dcd667dcac3bb82ae15ad70c0d`
- YES/NO price: `0.0015` / `0.9985`
- Duration: `81482 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/784b1050-b2c4-448e-a38e-351e65fb36f4.json`

### Market Selection
- Selected ID: `1105752`
- Selected condition: `0x8063a2c9fa21c4a1470b33fee132d6d61fb5b7dcd667dcac3bb82ae15ad70c0d`
- Selected question: Will Frank Donovan be the leader of Venezuela end of 2026?
- Matches top market: `true`

### Search Plan
- Keywords: `Frank Donovan, Venezuela leader, President of Venezuela, Venezuela end of 2026, Venezuela political leadership, 2026 Venezuela presidency`
- Queries:
  - Frank Donovan Venezuela leader
  - Frank Donovan president of Venezuela
  - who is the leader of Venezuela 2026
  - Venezuela president end of 2026
  - Venezuela political leadership 2026

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Frank Donovan Venezuela leader | 10 | 18 | news:ok(15), reddit:ok(3) |
| Frank Donovan president of Venezuela | 10 | 21 | news:ok(15), reddit:ok(8) |
| who is the leader of Venezuela 2026 | 10 | 33 | news:ok(18), reddit:ok(20) |
| Venezuela president end of 2026 | 10 | 33 | news:ok(18), reddit:ok(20) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Top US military commander visits Venezuela, meets new leader following operation to capture Maduro - Fox News | https://news.google.com/rss/articles/CBMiwgFBVV95cUxPeGNUM0JtUS1MOGJnRWxGa01xRW1qVVU0c2t1U2RYaHZQVzRTS2pvMDh2Z3ZLNkEyQkZmYkE0YnE2R045VUpVRU9rcUdqYlJVZV9od0Y3UFI3VnJyYjA1Q09zMG4wSWZ3SEw1VTRObnlMWlRVb1E5cVlxUHBST1F0MzJ1Ykg4QUd1RUlnLWtIMzBOYms2UjFPRnlzcno5X0doMzZXN295YTBmRXZ2aUs2QzRKMW4zQUdqOU9pcFZURVg3QdIBxwFBVV95cUxOMllQN3RpcVhyQkpVaHlzbUs5VUozc1ZsS3BnN01YenhQdjMwSk1wZnZIZjlqMTN6Sms2YXNpakllTVhmbGZlSWo0ZHgyenpUUlZNWW1nRndMOGZjN0NvVzltZzFta280WmdlWXJtVGFsOXF6SlRyZWRiT3ZzQTRGU29id3I0YjlTanVXX0hNNS01Rk9iZk1NRzBRQmNnVThGNUVEeWgxNnYycWh0M1JHckxETldfVkx4ZTRpcVlSSVdCNUN5M1Jj?oc=5 |
| news | US conducts military drill in Venezuela with navy ships and aircraft - Baird Maritime | https://news.google.com/rss/articles/CBMiswFBVV95cUxNLTRSM1I0bmdLZTk2cm0zTzBNdVJ6MVRLQjU2eklzNG5xc1VfNGRta25keFgtU1dZVG5wdjhWWktWeGpnRm5FOVVNbVNIQ2dRMDY0ZmhGSFhwYUpJcmYxYnd0YnItZUJBc2VCWjZ0MldseDBUdFlLT0dIVmI4YzY3amVTbE1VWXVVclc1a0xmbkFCbGRwRFBzaDJqaFRoZ2lBQ2dLb1RRbHdVUm5sUWhLY2U0b9IBwAFBVV95cUxQckJ6Q1ZjdzRkOGZQbnBMci02U3daUXJPTi1Ec2Vqbm5qQXJKaEhuV2dRWEROeWpubzRnVWhFbXhwQmdzQWVIZjFHaGhVMS00bFNCQ0ZyMVUzZVpVUTdWbFJOMWtGTkpOTFp3dHRZZ3EwaGxKQXFNT0NpeWlESGVIWWF3YTlfVTBsR1UyNGhzRUI4NXZJU1RHcWNKQUk2eFJqeC1wQmZSVzYxWU9JT0JoUTBrcWJwUGlkTWZNS19kNFE?oc=5 |
| news | Readout of SOUTHCOM Commander Gen. Francis L. Donovan’s meeting with Venezuelan interim authorities - southcom.mil | https://news.google.com/rss/articles/CBMi1wFBVV95cUxNb1M3eThORzdIRE1UOTRWR1hTWF9xLWF6dXRQVmpSLVU1ZDlERVBDLU1FRzdQY1M1ZkFNUEtDOUJ2R2JpQkNHYnhPT05DaEFuY2VWeHFKeTRFTWVuZmZtdXUyS1BTLUFGRXRRSHZrVnNITTktTVBWUkp0N1JnZmw1TG9qc2NIZlJnWG9xbHdpMDJOZkJMMXQ5ckJsQU1McnRtakM3RWVTZ1NyYXBYZTZuME1EN21pb29ENTlqOHVZSFg0TTQ2dm9NSkNGMFNOS19qZkl0b0kxVQ?oc=5 |
| news | U.S. Southern Command gets new commander amid tensions over drug boat strikes, Venezuela and Cuba - DefenseScoop | https://news.google.com/rss/articles/CBMilwFBVV95cUxQN2tYYzV4NDE3QkgzNkpmMGZDZGRENUFhNXNIcndQeWVHeGJZVHJQX3EzZ1V2MEtEZ2d3UG5VM1ZLNmZ1a0dady0wd3dDUVkyTVRjalRzUHB2X0NJSkR4TEZzeS1iMGpsSHAtNVdxb2tDUHlaY1VTT0x1TTE1QTk3UmZselA5bHl3Mjd3YVR6M093SXFvSmVn?oc=5 |
| news | Top US commander makes surprise visit to Venezuela for security talks - Reuters | https://news.google.com/rss/articles/CBMisgFBVV95cUxPNklZdDZkcjhueDR0ZXljMXFsXzZTVkdvaDVucGg3QlZrMGFGSmpmc2FycFF6dFFjdGRDZXd6RGJFR0cwSXdRNkwyYjFPR3NjX3JJUHVzQWZ6SGdvcU9uSjlVMnRyWk5Yb0pHRFpGLU9jd0prdHZDMk42aVNnWnNKblNxa3EwQVAxb1pqYzBtcHlKZFhrZ1JBdVROVnliZTZnczRZLTFTa3FmbnJpazlwSHN3?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0005`
- Confidence: `0.7200`
- Edge: `-0.0010`
- Reasoning: The evidence does not show Frank Donovan as Venezuela's leader or a credible candidate to become leader by end-2026. The closest match is Gen. Francis L. Donovan, a U.S. SOUTHCOM commander, who appears in reports as meeting Venezuelan authorities, not governing Venezuela. Other evidence points to Venezuelan figures such as Delcy Rodríguez, interim authorities, or opposition leader María Corina Machado. Given the extremely low market price, the likely probability is also extremely low, but the edge is too small and evidence quality is mixed, so no_trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.0005,
  "market_probability": 0.0015,
  "edge": -0.001,
  "confidence": 0.72,
  "reasoning": "The evidence does not show Frank Donovan as Venezuela's leader or a credible candidate to become leader by end-2026. The closest match is Gen. Francis L. Donovan, a U.S. SOUTHCOM commander, who appears in reports as meeting Venezuelan authorities, not governing Venezuela. Other evidence points to Venezuelan figures such as Delcy Rodríguez, interim authorities, or opposition leader María Corina Machado. Given the extremely low market price, the likely probability is also extremely low, but the edge is too small and evidence quality is mixed, so no_trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Readout of SOUTHCOM Commander Gen. Francis L. Donovan’s meeting with Venezuelan interim authorities",
      "url": "https://news.google.com/rss/articles/CBMi1wFBVV95cUxNb1M3eThORzdIRE1UOTRWR1hTWF9xLWF6dXRQVmpSLVU1ZDlERVBDLU1FRzdQY1M1ZkFNUEtDOUJ2R2JpQkNHYnhPT05DaEFuY2VWeHFKeTRFTWVuZmZtdXUyS1BTLUFGRXRRSHZrVnNITTktTVBWUkp0N1JnZmw1TG9qc2NIZlJnWG9xbHdpMDJOZkJMMXQ5ckJsQU1McnRtakM3RWVTZ1NyYXBYZTZuME1EN21pb29ENTlqOHVZSFg0TTQ2dm9NSkNGMFNOS19qZkl0b0kxVQ?oc=5",
      "summary": "Mentions Gen. Francis L. Donovan meeting Venezuelan interim authorities, showing involvement in Venezuela-related affairs but not leadership of Venezuela."
    },
    {
      "source": "news",
      "title": "US Military Commander Makes Surprise Visit to Venezuela",
      "url": "https://news.google.com/rss/articles/CBMiqgFBVV95cUxOcU5uaUlLTzAtcWVlRTVLQ3JjaVFoYjlXTFlKRkxpM0pKMUFJUzR5TmVDMjc3dm8xVDlYRTkwSFNKSFREbFd4MlM2WHI2RUNfU19taDBaQ2lEQ2h3bG1fR3Bma0p1YXE2bjRFRFRKU0FKZmZKMmZfUzk0ZTZack1YdGxTazFoRTI0VjRrVm84andwS1NmWDUzQWhJdVVpcXg0MDkxVzBKMTBhdw?oc=5",
      "summary": "Reports a U.S. military commander visiting Venezuela, which is the only weak connection between Donovan and Venezuelan political events."
    },
    {
      "sour...
```

## 77. Will Elon Musk win the 2028 US Presidential Election?

- Top market ID: `561250`
- Condition ID: `0x68e3c4e0dd8f82d010060032006fd157401b0bd8e04bd2953ae293e31eb99bf6`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `58729 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/73c09938-6843-448a-aa13-1d4c1fb5c6b0.json`

### Market Selection
- Selected ID: `561250`
- Selected condition: `0x68e3c4e0dd8f82d010060032006fd157401b0bd8e04bd2953ae293e31eb99bf6`
- Selected question: Will Elon Musk win the 2028 US Presidential Election?
- Matches top market: `true`

### Search Plan
- Keywords: `Elon Musk, 2028 US Presidential Election, US president eligibility, 2028 presidential candidates, Elon Musk political candidacy`
- Queries:
  - Elon Musk 2028 US presidential election
  - Elon Musk running for president 2028
  - 2028 US presidential election candidates Elon Musk
  - Can Elon Musk become US president eligibility
  - Elon Musk presidential campaign 2028

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Elon Musk 2028 US presidential election | 10 | 34 | news:ok(15), reddit:ok(20) |
| Elon Musk running for president 2028 | 10 | 33 | news:ok(15), reddit:ok(20) |
| 2028 US presidential election candidates Elon Musk | 10 | 33 | news:ok(15), reddit:ok(20) |
| Can Elon Musk become US president eligibility | 10 | 35 | news:ok(15), reddit:ok(20) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | 2028 US presidential election betting odds: Elon Musk, Donald Trump Sr. in the mix - Yahoo | https://news.google.com/rss/articles/CBMihgFBVV95cUxORDQzbGc1c1VzcUwydDRqUWlWMVFDZWdmTG8yY1BJMVpBN3RfdFJXSlpQb2V5aTZvc1k2ZnlrWF94WGRrMFhVbFkyekdVLW9Fdk8tVldsS2lfMkkta3FTMklrcXBsZXR4dEJfTjBqVEhlVU84Q0RZV25pWFVJeTdiVklkWHVHdw?oc=5 |
| reddit | The US presidential election of 2028 is down to Elon Musk and Kanye West. Who should we vote for? | https://www.reddit.com/r/AskOuija/comments/1k2uks4/the_us_presidential_election_of_2028_is_down_to/ |
| reddit | Could Elon interfere in the 2028 election? What other elections in the USA and the world are at risk? | https://www.reddit.com/r/ForUnitedStates/comments/1jy24bs/could_elon_interfere_in_the_2028_election_what/ |
| reddit | What can be done to protect the 2026 midterms and the 2028 presidential election to be interfered with by Elon Musk? | https://www.reddit.com/r/AskALiberal/comments/1khq3du/what_can_be_done_to_protect_the_2026_midterms_and/ |
| reddit | Oh God oh no Musk can actually become president in 2028 | https://www.reddit.com/r/Destiny/comments/1jnzl8s/oh_god_oh_no_musk_can_actually_become_president/ |

### LLM Decision
- Action: `BuyNo`
- Probability YES: `0.0002`
- Confidence: `0.9300`
- Edge: `0.0073`
- Reasoning: Elon Musk is constitutionally ineligible to be US president because he was born in South Africa and is not a natural-born US citizen. Multiple cited sources directly emphasize this barrier. For a YES outcome, either the Constitution would need to be amended, eligibility law would need to be radically reinterpreted, or the market would need to resolve under an unusual edge case despite ineligibility. Those scenarios are extraordinarily unlikely by 2028. The current YES price of 0.75% appears too high relative to the legal barrier.

LLM raw output excerpt:

```json
{
  "action": "buy_no",
  "probability": 0.0002,
  "market_probability": 0.0075,
  "edge": -0.0073,
  "confidence": 0.93,
  "reasoning": "Elon Musk is constitutionally ineligible to be US president because he was born in South Africa and is not a natural-born US citizen. Multiple cited sources directly emphasize this barrier. For a YES outcome, either the Constitution would need to be amended, eligibility law would need to be radically reinterpreted, or the market would need to resolve under an unusual edge case despite ineligibility. Those scenarios are extraordinarily unlikely by 2028. The current YES price of 0.75% appears too high relative to the legal barrier.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "2028 US presidential election betting odds: Elon Musk, Donald Trump Sr. in the mix - Yahoo",
      "url": "https://news.google.com/rss/articles/CBMihgFBVV95cUxORDQzbGc1c1VzcUwydDRqUWlWMVFDZWdmTG8yY1BJMVpBN3RfdFJXSlpQb2V5aTZvc1k2ZnlrWF94WGRrMFhVbFkyekdVLW9Fdk8tVldsS2lfMkkta3FTMklrcXBsZXR4dEJfTjBqVEhlVU84Q0RZV25pWFVJeTdiVklkWHVHdw?oc=5",
      "summary": "Musk appears in some 2028 betting discussions, showing that traders and media are at least speculating about him."
    },
    {
      "source": "news",
      "title": "President Elon Musk? Polymarket Traders Can’t Stop Betting On It. - Barron's",
      "url": "https://news.google.com/rss/articles/CBMimgFBVV95cUxNMDF3eklCR0hLa05sUV9sV1o0S2VEOHQzT2dIVDJoN0FKMFY2NUFQMDF6ZndUX2E3X3VVQlFXSVFlT0NvUzVjRFd5Rld4SnNRT3FHUmFXUi1xZU9NYTQ1VlJnSjJoTlpzbjBZOEN3RFZmY3BGamdjeWIxWURHQzB3NDBsd21INWpJWDhQRWppNGxvREVadzNsamF3?oc=5",
      "summary": "Reports that prediction-market traders continue to bet on a Musk presidency, but this is mainly speculative and does not overcome the eligibility issue."
    },
    {
      "source": "news",
      "title": "How Elon Musk's new political party could become a reality - Axios",
      "url": "https://news.google.com/rss/articles/CBMihwFBVV95cUxNZldtVXZYc01xbV9B...
```

## 78. Will Cory Booker win the 2028 Democratic presidential nomination?

- Top market ID: `559665`
- Condition ID: `0x1970bcce75e3674660917ae4685b433a9b1e0152d810a8d7c346dfd5e00694c2`
- YES/NO price: `0.0085` / `0.9915`
- Duration: `87259 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/0c3a9155-7112-4dcb-8416-8a820612ee42.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559665`
- Selected condition: `0x1970bcce75e3674660917ae4685b433a9b1e0152d810a8d7c346dfd5e00694c2`
- Selected question: Will Cory Booker win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Cory Booker, 2028 Democratic presidential nomination, 2028 Democratic primary, Democratic nominee 2028, U.S. presidential election 2028`
- Queries:
  - Cory Booker 2028 Democratic presidential nomination
  - Cory Booker 2028 presidential campaign Democratic primary
  - 2028 Democratic presidential nominee odds Cory Booker
  - Democratic primary 2028 candidates Cory Booker
  - Will Cory Booker run for president in 2028

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Cory Booker 2028 Democratic presidential nomination | 10 | 30 | news:ok(15), reddit:ok(15) |
| Cory Booker 2028 presidential campaign Democratic primary | 10 | 28 | news:ok(15), reddit:ok(13) |
| 2028 Democratic presidential nominee odds Cory Booker | 10 | 16 | news:ok(15), reddit:ok(1) |
| Democratic primary 2028 candidates Cory Booker | 10 | 28 | news:ok(15), reddit:ok(20) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | New Poll Shows How Top 2028 Potential Democratic Candidates Have Shifted - Newsweek | https://news.google.com/rss/articles/CBMiqgFBVV95cUxORVE3S3Nxd0JZdHpSSGlXUjZvVXhqLXRyX0VYNXMySEtYVG5iZjVWczROMnNGYTg3a2wtZnBkU1RsNUg5Zlo3ODQxUVh6VFh0SEgwQmJZUVpSUnl3TTZvSVd1QmJtNTQ2bmxkVnZOMVJfLUhWa0FmWTVjQ0J2eHhBbHdEYUdleWliSmJvVkNvSVA2S3dsQ0p3Uzd5SWtxMG9iVmNjb1FsRzFzZw?oc=5 |
| reddit | [Event] The Election of 2028 | https://www.reddit.com/r/Geosim/comments/f45d4v/event_the_election_of_2028/ |
| news | Analysis \| Who’s leading the wide-open 2028 Democratic presidential field? - The Washington Post | https://news.google.com/rss/articles/CBMirgFBVV95cUxPZHpVMTIyNE84czNfOXFfUkZfMjNaTTlnNzVoU1NCejBvSG1wekpKREZ2QXZSbXVBNlZINHVHMVF3S0ZsVlZSYk1FVkdLTEk2RS1MdTNTRjA1MzhqSUt1cFRHUXhER3B6MmtJcTE5QkVUWmJrYTRGMHBlcHFXQ1JsQlA3NzE4TFRia3dtcF9QNmxpV2xFcm52NWdjdmlaZkkwTHIxTVZLNXZvNl9tLVE?oc=5 |
| news | A way-too-early look at 2028 Colorado Democratic presidential primary - The Coloradoan | https://news.google.com/rss/articles/CBMirgFBVV95cUxQMkNEcUFCYWpDZnBvWFZ0YjJrbm51Ylg2ZVpvVmk5VWJkbzdPZVA4dWNLdk5tV1NZVjNaRXVwWlViLWVKQ2NlV0ctNG0tTExtMDlhVS1kTTFFb2Q2cW91LWZxbzFsNVZsaGkzTzJ6VEh2SzZSRFF3TTBiZHlwc2lZMFpvdERvX1V3ZEFfb0pidVcwUHc5NWNzd1lhQ091bmFzMG9YaDdwMW1jMEJLM0E?oc=5 |
| news | Sky News Digital Presenter Gabriella Power weighs in on the top contenders to be the Democratic Party’s presidential can... | https://news.google.com/rss/articles/CBMi3wFBVV95cUxPUkRMMkJXQnhwMlAtcHYzRnhHRDRqNDU3M2EtNzJoRGRLTGdqalpQZTN1NUJJb21DcEVXaTAyNlU2cHdLQ3pmekNzeGFaSzdWU1dycFBzb0V3emdlSllNQTlPX0J5NmpwZElTdmlVa1drQ1VrZF9CeFpFU2VkT0Ntel80VGpkQUlnUXEyUkh0OTIzckNCdl9CUElUV2lWWm5DNHdpYXRMandGZzNpNUV5MG5KU0lrT3NnX2I4VmlnbnRxWjVkVFBmT0JfRHRUX0JoQ0xJMFZKX3U5aFRJLTZn?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0180`
- Confidence: `0.3500`
- Edge: `0.0095`
- Reasoning: Cory Booker is plausibly in the 2028 Democratic field: he has national name recognition, previously ran for president, and recent reporting says he is not ruling out another bid. However, the evidence does not show him as a leading contender. Most 2028 coverage frames the race as wide open with many stronger or more frequently discussed alternatives such as Gavin Newsom, Gretchen Whitmer, Josh Shapiro, Pete Buttigieg, Kamala Harris, Andy Beshear, and others. Booker's 2020 campaign failed to gain traction, and there is no clear evidence yet of a major donor, polling, or institutional advantage. I estimate his true probability modestly above the market's 0.85%, but the long time horizon and weak evidence make this a no-trade rather than a confident buy.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.018,
  "market_probability": 0.0085,
  "edge": 0.0095,
  "confidence": 0.35,
  "reasoning": "Cory Booker is plausibly in the 2028 Democratic field: he has national name recognition, previously ran for president, and recent reporting says he is not ruling out another bid. However, the evidence does not show him as a leading contender. Most 2028 coverage frames the race as wide open with many stronger or more frequently discussed alternatives such as Gavin Newsom, Gretchen Whitmer, Josh Shapiro, Pete Buttigieg, Kamala Harris, Andy Beshear, and others. Booker's 2020 campaign failed to gain traction, and there is no clear evidence yet of a major donor, polling, or institutional advantage. I estimate his true probability modestly above the market's 0.85%, but the long time horizon and weak evidence make this a no-trade rather than a confident buy.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Booker ‘not ruling out’ 2028 presidential bid",
      "url": "https://news.google.com/rss/articles/CBMihwFBVV95cUxOLWlyMXNoellHSGJkeFU0ZjA4cnhyYi1vb3h1ZnNJVUEzUE55NTBQLWFCM0dsSDVjQ1JUSEtwazhDem5ia3dQNnRIWTFvSUIzbno0Y1JTV2ZUWEljZGlwYXB0QW40eGJXdVkwcExBZHNGV0FYbFpMNVJ5Y3kyTk9rUFNqRHRGTjjSAYwBQVVfeXFMTjFRY20wYXJQNVBkcDF3RFB4bnlaY0NEbkRjMl8tUmhOWW02d2hfYjQxb2Jhd3h2eVlXWWMwbEZXUWF4c3NfMHJOVlEzY09keU05UFljU1FyWW9ic1ZXX0s3ak84My1EOURkaXJYQVNEblU5OVh4R0dicVNHanpkOVJZcGpQQlEzX19YT0o?oc=5",
      "summary": "The Hill reports Booker is not ruling out a 2028 presidential run, indicating he remains a possible candidate."
    },
    {
      "source": "news",
      "title": "Sen. Cory Booker says he's 'definitely not ruling out' a possible presidential run",
      "url": "https://news.google.com/rss/articles/CBMisgFBVV95cUxNTHhyNFphaEVBazFQM3ZLZUhhbVlkXzJRd1pibmpUbzJ5Si1iMS16Z0dtS0lLbjVVTEl1b21zalFZODkxWXN1YnQyWXdYRW1ydTJmZDlBWGRJTXhIM0NzRDlIUnNIaDlEbmNfWnBGQkFJQjAtNVFxcHQ4RGw4RVY1aGdyazNQcldMTXNDU2xMdzI0X1Z5amh4SjFVbjdRekZ4...
```

## 79. Will Jon Stewart win the 2028 Democratic presidential nomination?

- Top market ID: `559675`
- Condition ID: `0xfee07be730188c94cd3644ed6f107fa3ea2dfab9989ce8d39aeeae064766abe3`
- YES/NO price: `0.0225` / `0.9775`
- Duration: `56963 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/fab2c1f1-ee47-47e7-88a1-a4eaf71344cf.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559675`
- Selected condition: `0xfee07be730188c94cd3644ed6f107fa3ea2dfab9989ce8d39aeeae064766abe3`
- Selected question: Will Jon Stewart win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Jon Stewart, 2028 Democratic presidential nomination, 2028 Democratic primaries, Democratic Party nominee 2028, U.S. presidential election 2028`
- Queries:
  - Jon Stewart 2028 Democratic presidential nomination
  - Jon Stewart 2028 presidential run
  - 2028 Democratic presidential nominee Jon Stewart
  - Democratic Party 2028 presidential primary candidates
  - Jon Stewart politics 2028 election

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Jon Stewart 2028 Democratic presidential nomination | 10 | 23 | news:ok(15), reddit:ok(20) |
| Jon Stewart 2028 presidential run | 10 | 21 | news:ok(15), reddit:ok(20) |
| 2028 Democratic presidential nominee Jon Stewart | 10 | 22 | news:ok(15), reddit:ok(20) |
| Democratic Party 2028 presidential primary candidates | 10 | 24 | news:ok(15), reddit:ok(20) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| reddit | Wes Moore is the Democratic Party ‘s best candidate in 2028 | https://www.reddit.com/r/YAPms/comments/1gsbedh/wes_moore_is_the_democratic_party_s_best/ |
| reddit | A loon’s observations: Wes Moore is the Democrats best candidate in 2028. | https://www.reddit.com/r/AngryObservation/comments/1gsbdjy/a_loons_observations_wes_moore_is_the_democrats/ |
| news | 2028 Democratic Presidential Nominee Draft Margaret Thatcher (2kMuEmE1CN) - Mshale | https://news.google.com/rss/articles/CBMiYEFVX3lxTE8wS2RIRnV2d0pBakVGOXdVSWlnX09Fcm1TckIwMHU2d1ZfZk45TFFibUZVbnFqTm9QSHpvR2VJSTg5MjB0c0QwVHE5a2tUSjRLNWRVN29GQWZ3MXM3ejdFWg?oc=5 |
| news | Can Jon Stewart be the 2028 Democratic nominee? Given the competition, why not? - Washington Examiner | https://news.google.com/rss/articles/CBMiqwFBVV95cUxPWFNuV2FxT2l2TWpoRl8tbGFxZWtKRUNLblh0b0RESVVySjR2WUNWQnFQbVN2eExES1VVeEp1ZUFudmIyZTdPbERBcTMySmZpUFNJYXB3WnJKLXZsdFRGcm1IT2F4LThTdnU0a2VzV2poUTdSeTdXeXh2VzVWNjdUbzljblc3T1ZKTUNOc1J6bUZJWk1mT0NtTnVfTnpZMktrbDFFZHZFSWtkdjQ?oc=5 |
| reddit | Echelon Insights poll (March 10-13) has AOC tied with Cal. Gov. Gavin Newsom for 3rd place in the 2028 Dem. primary. Giv... | https://www.reddit.com/r/VaushV/comments/1jcxzkx/echelon_insights_poll_march_1013_has_aoc_tied/ |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0100`
- Confidence: `0.5500`
- Edge: `-0.0125`
- Reasoning: Jon Stewart has some media and grassroots chatter as a possible 2028 Democratic nominee, but the evidence is mostly speculative commentary rather than signs of an actual campaign, donor operation, polling strength, or party support. His own public comments appear to frame calls for him to run as a reflection of public frustration rather than a concrete plan. The Democratic field is likely to include major elected officials with much stronger institutional paths. I estimate his chance below the market price, but given the long time horizon and weak evidence, no_trade is preferred over an active short.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.01,
  "market_probability": 0.0225,
  "edge": -0.0125,
  "confidence": 0.55,
  "reasoning": "Jon Stewart has some media and grassroots chatter as a possible 2028 Democratic nominee, but the evidence is mostly speculative commentary rather than signs of an actual campaign, donor operation, polling strength, or party support. His own public comments appear to frame calls for him to run as a reflection of public frustration rather than a concrete plan. The Democratic field is likely to include major elected officials with much stronger institutional paths. I estimate his chance below the market price, but given the long time horizon and weak evidence, no_trade is preferred over an active short.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "We Might Just Need to Draft Jon Stewart",
      "url": "https://news.google.com/rss/articles/CBMigAFBVV95cUxPLVFuV0FNQ0pZWExRTGk1TVVXM1EwcnNSWm9qVTZIdTR6MWNpbG82eDRmYVdJRmUzQVlleVBubm1RUjlweTBMNjhMLWtTN3ZkSEtGejh5anl4TGQ2OWYwTjVXR0FvRTFmUUMtTGxKcmNqTzNMTk51aEtCdGM0ZU9CTg?oc=5",
      "summary": "An opinion piece argues for drafting Stewart, showing some appetite for an outsider candidacy."
    },
    {
      "source": "news",
      "title": "Charlamagne tha God floats Jon Stewart for 2028 bid",
      "url": "https://news.google.com/rss/articles/CBMimAFBVV95cUxNMm15TS1lNkw4NkhEZnpaRWZja0tVZTRCS2k4NmZMck5VQXRtdXA0Q0dXSFNpaHliX0FVZFpEMDVSUmtjZnhENkRfYzBOb1pSVk1iTTR2bU5tUU5NXzFQRE9lTGFfbFRtRjBVWXM1R2hqeUNpY24zWEp5Y2U2a2stMUdocEU5eUZ4dE1CYU9JaS1TS3dxWTV3R9IBngFBVV95cUxNcE1ZWDRHUWpGcERfVVpvRTRoaklpeTZuUzNDUWxiRXhnbTZnclZzSlFGdXlPcFotdE5Ra1FoMUJ3QjVWRm5Za212SDRLblVqTlQ4TnVoX2xodjhNWXRUSllpRm1vS25jc0Z1aHB4S0dZc1o5ZWVUeUtsdGFlMWQ5YTJ4YmRIZ1JSaktKSUJ1SjNMdHZQUWJ0WnEzVG5qUQ?oc=5",
      "summary": "A prominent media figure publicly suggested Stewart as a possible 2028 candidate, adding to visibility around the idea."
    },
    {
      "source": "news",
      "title": "Ca...
```

## 80. Will Steve Bannon win the 2028 Republican presidential nomination?

- Top market ID: `562001`
- Condition ID: `0xd5659eea81cada0bac656f5a9099861786cbae6755e2e1ac2c9e9441908b551f`
- YES/NO price: `0.0085` / `0.9915`
- Duration: `71161 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/d36ccff0-ac14-4ea2-914f-a260802fe1a7.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `562001`
- Selected condition: `0xd5659eea81cada0bac656f5a9099861786cbae6755e2e1ac2c9e9441908b551f`
- Selected question: Will Steve Bannon win the 2028 Republican presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Steve Bannon, 2028 Republican presidential nomination, 2028 GOP nominee, Republican primary 2028, US presidential election 2028`
- Queries:
  - Steve Bannon 2028 Republican presidential nomination
  - Steve Bannon 2028 GOP nominee odds
  - 2028 Republican primary candidates Steve Bannon
  - Will Steve Bannon run for president in 2028
  - 2028 Republican presidential nomination prediction market Steve Bannon

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Steve Bannon 2028 GOP nominee odds | 10 | 17 | news:ok(16), reddit:ok(1) |
| 2028 Republican primary candidates Steve Bannon | 10 | 20 | news:ok(15), reddit:ok(5) |
| Will Steve Bannon run for president in 2028 | 10 | 20 | news:ok(15), reddit:ok(20) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Steve Bannon says ‘there is a plan’ for Trump to be president in 2028: ‘We had longer odds in 2016 and 2024’ - The Indep... | https://news.google.com/rss/articles/CBMiqAFBVV95cUxOZUZwNDVpR0lVU2xITXE2ckxSY0FHWk9ENVJPZ2NQdGFqcHFKSEduN1lHTEY4V3AyV1BnTldPNGViamd3WWF6UFF6cS16UlhoQ0ZoQ0N2eWhqZ25MSklrcTFqVE5URHhVcjl6SWVLSlgyYW9BVlJoLUZITlBlcjJ5WFhLaGFsTTJnaEV4MldvVTFRRDE0RERlR3RiOGk4UnBxWmtpY0ROUlQ?oc=5 |
| news | 2028 Republican Nominee Odds for President - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxNSWc4eWU4d3p5UDMyWUtNTlA0eUlIMktvQkJVaE9KaXhCMXZkU29yRzFKc0NhOUstUHhJdDc4aE9USlBLTGhNMUJjNlV5WXBXZWNxT25NTFpVbEZFa1Bydk5XU05hcnQ3ZzZ0Ri1lcW94Uld0VjRZS0F3UTM3WUhMSzRrSQ?oc=5 |
| news | Is Trump’s MAGA ally Steve Bannon eyeing a 2028 Presidential bid? Can he outdo JD Vance - The Economic Times | https://news.google.com/rss/articles/CBMi8wFBVV95cUxPOVlkQktuclFUY2dFdk13aUMxelFvcXB4bURlVWJxWVZyS1JVSXU1clBLOUhrbHBOUFpnVDNhSENzT2dYWmhLbkJHUW1kU2xDQWhHQldtLU83V21qYUx1MDBqS0dON2N6dUpkUVV1Q1Vsb1FfWmFIVERRcXk0bDFYbkNNZFlrV3FYaEpkSkRXM3lwUFBlNElIXy0xOGN5UzM1dWh0cnhfcVp4a0pYdjk5OTNUcFBVRUVtRjdYbmNpV2NNQ0t2ZWFSZk9la2hUdFhBTl81dVFSRFZvdTlVTVFFb251VVFGR2tzOFRpbmxJWHJJbWPSAfgBQVVfeXFMTmlXaTlSQnJVUUVtbG5rbnRmdjhSaDV5WVlkcXJiWlJDUHpyOGhPdlVjVkdRRUhkXzZjZXhraG4wVjRPV01zb2p4TWlkaHh5Q2Y1NGt2bjhRVGlRY1NhVnFsSjRTRU11TnI0T0Y0VU5nb1VvOEVsOWFJQlFYRW1ieDMtd0pnUHU3S0hFQk1LRWdvUkJ2YXo5cVZQemM0NXVlNDlVNEk1MWVTVmxqNjlfRkMweENSMHlPc2M3dHhrNmE4TWl1eDJ6bnlONWJqajhTaFY2TEt3ZFh2andyMUREXzNyOFNEVTE5bU5xaEV0ZWlpVW5IbWQwbHE?oc=5 |
| news | Who the early favorites for the 2028 GOP ticket are right now - The Coloradoan | https://news.google.com/rss/articles/CBMirgFBVV95cUxPQUdBT29zOTNBUlp6TmRDMzJDU1lDbXdHeUdRaHUzdG0tZnNSbEpGazJrMVkydkNuWmJ3MWFSYjFXTWZpYWlHdEdNTGFNd2psV0xVSjcyeExORjMzWk9aS1JTbU52ck1Pa2xremVDTUtUbXhLUzIzRUtGWkFLRFpNZUJpZFNRcUJPVDJ0eEx1S2dPYzJxMzhZeENHbmFtNm9QZlc2YW13QjV2NEJ3R0E?oc=5 |
| news | Here are the top GOP contenders to succeed Trump for president in 2028 - The Hill | https://news.google.com/rss/articles/CBMiigFBVV95cUxOVHpQc092SWVxNHJvV1Mtc1J2UHlpbkR5M1Y2ZWk3dUlHUmxTLVhtMk9NX1NTY2NNUURiTjAwRXhUcURfM1k0WndfQlRMUEkxX1hiVGY0dXotZnRkMU5PM0J4Rk83QW1jS2ZmODJCZS1XSTFHQWV5X1JpU2dSZGtROEhNZXpsOGE5YXfSAY8BQVVfeXFMTkhrNUxqY1NNZzJBUDZqdEVGQkMzWjFVQWVTOFlyVDlQTHh4U2MzaklhSjFWaUExeURsblhMWHM1TzhnX0gxX0hnZnJOWlRDcnBfWDVoVU83VW5MVVRlb3VKMXRfTjAzeGRWWnZPcU9MWnA0ZW1NZVJWN1N2SGkyR2ZVYi1tU0Y1b2w0enctQXc?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0040`
- Confidence: `0.5800`
- Edge: `-0.0045`
- Reasoning: Steve Bannon is reportedly exploring or signaling a possible 2028 run, which makes the market nonzero. However, the evidence suggests any run would likely be symbolic, factional, or aimed at influencing MAGA politics rather than winning the nomination. He has no elected-office base, is highly polarizing, would be in his mid-70s, and faces much stronger likely contenders such as JD Vance. Current evidence does not justify a high probability, but the market is already very low, so the edge is too small and uncertain for an active trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.004,
  "market_probability": 0.0085,
  "edge": -0.0045,
  "confidence": 0.58,
  "reasoning": "Steve Bannon is reportedly exploring or signaling a possible 2028 run, which makes the market nonzero. However, the evidence suggests any run would likely be symbolic, factional, or aimed at influencing MAGA politics rather than winning the nomination. He has no elected-office base, is highly polarizing, would be in his mid-70s, and faces much stronger likely contenders such as JD Vance. Current evidence does not justify a high probability, but the market is already very low, so the edge is too small and uncertain for an active trade.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Scoop: Bannon quietly making moves toward 2028 run",
      "url": "https://news.google.com/rss/articles/CBMickFVX3lxTFBPY1FtZVlrZUEzNHlFbFFWZFE5VWpfSm9tOTM3ZFpmbmp0Ny0xNEcxTkxqa19YNm44dEZMeDMtdmxZZ0YtY0pVSVpyMlpWdUlIVG9VRWV6OVFIc2dOblBEamJGQ1Q0VnVuX3hEcFpjYmpGUQ?oc=5",
      "summary": "Axios reports Bannon has been quietly making moves toward a possible 2028 presidential run, supporting a nonzero probability."
    },
    {
      "source": "news",
      "title": "Steve Bannon Reportedly Teeing Up 2028 Run, But With A Twist",
      "url": "https://news.google.com/rss/articles/CBMigAFBVV95cUxNS196MDhFbGt5VmpYRlJVQmNEQTNod1lrRzdrdGtyamZVOHZVM2lOdnY0a1NjUXZTdDJEZlc4SXRySVlWbjJYd1NHMFgxTm40cVpJd25BTW9HQVhFQkdkWENpNGMyY2R4cklvak95ajExanRsNWV1Ni1jcnJmRElnUNIBhgFBVV95cUxPaFMxdENEWGZwTXZnTkx1STlhdWMya2RHRDItSjhEdy1BemdBczRZeEhHT1pRdDVtcHlyNTZnLTlRTmUzNGVKa0Yzc3pmRHZ0RzYwdGQ2Mzl2QkpmaDZ2V1NFRE9JRHJrZHp2QmwxdjUyZHNCN0FVNG9yZkpqUXJmVW5wQmVLUQ?oc=5",
      "summary": "HuffPost notes reports that Bannon may be preparing a 2028 effort, though the framing implies an unconventional or conditional campaign."
    },
    {
      "source": "news",
      "title": "Is Trump’s MAGA ally Steve Bannon eyeing a 2028 Presidential bid? Can he outdo JD Va...
```

## 81. Will Mark Cuban win the 2028 Democratic presidential nomination?

- Top market ID: `559662`
- Condition ID: `0x9d4f94f82de9d13ff1d3318639ab9000ee2533949e525343156f374fb00bd9b1`
- YES/NO price: `0.0095` / `0.9905`
- Duration: `75265 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/6a8c5315-0803-4b8e-aab7-9e085eac955e.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559662`
- Selected condition: `0x9d4f94f82de9d13ff1d3318639ab9000ee2533949e525343156f374fb00bd9b1`
- Selected question: Will Mark Cuban win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Mark Cuban, 2028 Democratic presidential nomination, 2028 Democratic primaries, Democratic Party nominee, 2028 US presidential election`
- Queries:
  - Mark Cuban 2028 Democratic presidential nomination
  - Will Mark Cuban run for president in 2028 Democrat
  - 2028 Democratic presidential primary candidates Mark Cuban
  - Mark Cuban 2028 president campaign news
  - 2028 Democratic Party presidential nominee odds Mark Cuban

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Mark Cuban 2028 Democratic presidential nomination | 10 | 17 | news:ok(15), reddit:ok(11) |
| Will Mark Cuban run for president in 2028 Democrat | 10 | 23 | news:ok(15), reddit:ok(17) |
| 2028 Democratic presidential primary candidates Mark Cuban | 10 | 25 | news:ok(19), reddit:ok(7) |
| Mark Cuban 2028 president campaign news | 10 | 24 | news:ok(15), reddit:ok(20) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | A way-too-early look at 2028 Colorado Democratic presidential primary - The Coloradoan | https://news.google.com/rss/articles/CBMirgFBVV95cUxQMkNEcUFCYWpDZnBvWFZ0YjJrbm51Ylg2ZVpvVmk5VWJkbzdPZVA4dWNLdk5tV1NZVjNaRXVwWlViLWVKQ2NlV0ctNG0tTExtMDlhVS1kTTFFb2Q2cW91LWZxbzFsNVZsaGkzTzJ6VEh2SzZSRFF3TTBiZHlwc2lZMFpvdERvX1V3ZEFfb0pidVcwUHc5NWNzd1lhQ091bmFzMG9YaDdwMW1jMEJLM0E?oc=5 |
| news | Opinion \| The 2028 Democratic Presidential Contenders, Ranked by Nate Silver - The New York Times | https://news.google.com/rss/articles/CBMiiwFBVV95cUxPVlJjQzFrbERHZmx1Y1NVQTVHMDhMQ0xtVjc1XzJqZ1VKZDZ5NThtS1JCM204NUhGamJFZERTMERicXBXaXFRZnhKTUMydVVpT1d0Z3NVLWJmSHNfdnpxYlR2T1RHZzJGV1ZEU1p2cVlfT25rTHhDNDFSbk1LeHRpX3JlZEk0cDJocTZv?oc=5 |
| news | New poll pegs Mark Kelly as a leading 2028 presidential contender - Phoenix New Times | https://news.google.com/rss/articles/CBMilwFBVV95cUxQY1VObnl1VTd0RE0xY3pncDF2WXVKbDYtTTBHNmtQVTFCNjI0UEtWZ1J6WjdUVHhsREFGakhwZU9wWWRKTGFZYTFQM2RvTXFDZGFzTzZxRjFpc2UyT0RSX3RvWnNhbURCNnpVREdzbUV5ZDJKTkVIVmh3Slk2V3htOHBRb0VJdVcxb3pZV1VWbUJaWHZqS0Q0?oc=5 |
| news | These 12 Democrats are the early top contenders for the party’s presidential nomination in 2028 - Advocate.com | https://news.google.com/rss/articles/CBMiakFVX3lxTE5qaEVLaGZvQ3VucGw3MmZKcHMwNTcwNGRQUGotU0J2d21PU0FYbGpjX2p1ZmtfZ0FEN0xTVURYSkI2enF5SWhIblUxU3dERE1TRlVsLWFNdVBkMDRmSTJaQktSVlVfMkJvZ2c?oc=5 |
| news | 2028 Democratic Presidential Nominee Odds & Predictions - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxONVB6UnBBdFFvbV9OX0dhMER5VHNLa1B5ZHlxdnphY2hEWGtLclU5d1BJTGthVkJDVHBhcktNRWJMcHp2SXFFak1oR2U1UUN4N2Nua1I0X21pVVJ2YlpVcG82QnNmS3VpM1VQc3dnVmtlUmZpY3lHYjZuVG1yQm1hYktsMA?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0070`
- Confidence: `0.4200`
- Edge: `-0.0025`
- Reasoning: Mark Cuban has some media attention as a possible outsider 2028 candidate, but the evidence suggests his candidacy is highly conditional and speculative. He is not a Democratic officeholder, lacks an established primary coalition, and early coverage/polling focuses on figures such as Buttigieg, Booker, AOC, Beshear, Kelly, Newsom, Whitmer, and Harris rather than Cuban. His stated trigger for running appears tied to an unlikely Trump third-term scenario. The market price around 1% is broadly plausible, with only a small negative edge, so no trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.007,
  "market_probability": 0.0095,
  "edge": -0.0025,
  "confidence": 0.42,
  "reasoning": "Mark Cuban has some media attention as a possible outsider 2028 candidate, but the evidence suggests his candidacy is highly conditional and speculative. He is not a Democratic officeholder, lacks an established primary coalition, and early coverage/polling focuses on figures such as Buttigieg, Booker, AOC, Beshear, Kelly, Newsom, Whitmer, and Harris rather than Cuban. His stated trigger for running appears tied to an unlikely Trump third-term scenario. The market price around 1% is broadly plausible, with only a small negative edge, so no trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Mark Cuban says Trump running for a third term would push him into 2028 race",
      "url": "https://news.google.com/rss/articles/CBMimwFBVV95cUxPMzhBWU55WEk2eVFGTlplc2FkNk5qdXdTRHVBTmRQMXVBMjJFd043T0VTODZEczRNa29iYVJFS1o3NndQUjdZa1pkaDY4MzF6dDZTTDVHbnU2eUZ6cWFrUHh5eGctd2tDSDR3c2xJT1hiOXpLelRIU1VKWlFsR3ktVmlGNGQ5WWdHTFdQMkhucDh6cXBQYVpPYzlxY9IBoAFBVV95cUxNN1Fsd3V5ampjME9zU1JEWnJmVl80d3ptalAwZm9INktVa0prRHBsaFdmRDlxNU9mbUJCVUhSWm5sQ3EtakVxSnVSRVVLcHh3cGFPV2s0YjVTSjhtc3hSbGNzYTRXZ2c1ZHp0RHRyLXdXcUgwRm9YRDB0dXpBckI3MkVJWWFvNzBqRVRNRG1VZkw3dzc1OHZzbHRqS3ZXaWhT?oc=5",
      "summary": "Cuban has publicly floated a possible 2028 run, though only under the unusual condition that Trump attempts to run for a third term."
    },
    {
      "source": "news",
      "title": "Is Mark Cuban the Loudmouth Billionaire that Democrats Need for 2028?",
      "url": "https://news.google.com/rss/articles/CBMiugFBVV95cUxQMGNrUjZqVkRWc3NscXpaZGt1S0NKUC00QTQ4NFowUmRUbERQZ0tPYmZxSkFVV1pIWnRxT1RXRGI4WnY5enJvM2ozUnJzMFZ2aWRYTjN5dlBaNVlObnN3a1oxZGQ4eFYxWWxTRG5qdkRkNnRSdlY2cGNma2gtUDBaOXhyWjJoSHFlZDUyRGpaQnhnOG12aHZwWGptMUtfTkF0Wjh1eUd3MjFDLU55MzVsQV9Rd1ZRQmhjS0E?oc=5",
      "summary": "Bloomberg coverage indicates some elite/m...
```

## 82. Will John Fetterman win the 2028 Democratic presidential nomination?

- Top market ID: `559673`
- Condition ID: `0xca1d1139b0c3a29983407f499476ae642482788e841a277eb86faeeb9fa4a85c`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `88656 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/e73102d4-cf96-4d2d-96f1-566d06416c88.json`

### Market Selection
- Selected ID: `559673`
- Selected condition: `0xca1d1139b0c3a29983407f499476ae642482788e841a277eb86faeeb9fa4a85c`
- Selected question: Will John Fetterman win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `John Fetterman, 2028 Democratic presidential nomination, 2028 Democratic primaries, Democratic Party nominee 2028, U.S. presidential election 2028`
- Queries:
  - John Fetterman 2028 Democratic presidential nomination
  - John Fetterman 2028 presidential campaign
  - 2028 Democratic primary candidates John Fetterman
  - Democratic Party 2028 presidential nominee odds
  - John Fetterman presidential ambitions 2028

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| John Fetterman 2028 Democratic presidential nomination | 10 | 25 | news:ok(15), reddit:ok(18) |
| John Fetterman 2028 presidential campaign | 10 | 22 | news:ok(15), reddit:ok(20) |
| 2028 Democratic primary candidates John Fetterman | 10 | 35 | news:ok(25), reddit:ok(20) |
| Democratic Party 2028 presidential nominee odds | 10 | 23 | news:ok(15), reddit:ok(9) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | What Chris Rabb’s win in Philly could mean for the 2028 Democratic battle to replace John Fetterman - Inquirer.com | https://news.google.com/rss/articles/CBMiuwFBVV95cUxNOHlXcVdUM29JWDZVTGkzNXM4d3B1NnFGd3VuZXlZcHRZT2RDTHJMQ1RPUkJMb2dMX0R1X0lmdFpJZV9ZUzkwQzBkMUM1TlNiTjdxT0RuQXd0ZXRjQWdjWnRSaGxBcHh0TC14ZmROQ2NISF8zM2ZwZTNiWUxNZE9qb2NHSnBWcXRPX090YWE5akNQR29kNE1BMjc3ZFA4Z2lxSk1FY2pmcldXLXpibmJzSkhWVlFncEF6N19z?oc=5 |
| reddit | What Ocasio-Cortez Wants for the Democrats (NYT) AOC was interviewed by the NYT opinion writer | https://www.reddit.com/r/Political_Revolution/comments/1jo0wbp/what_ocasiocortez_wants_for_the_democrats_nyt_aoc/ |
| reddit | Senator Warnock on Presidential Shortlists for 2028 | https://www.reddit.com/r/AfroAmericanPolitics/comments/18rbxsu/senator_warnock_on_presidential_shortlists_for/ |
| reddit | The Democratic Primary Results &amp; Convention of 2028 \| In Futurum | https://www.reddit.com/r/Presidentialpoll/comments/151ji6d/the_democratic_primary_results_convention_of_2028/ |
| news | Will John Fetterman run in 2028? Pennsylvania Democrats offer no support - USA Today | https://news.google.com/rss/articles/CBMi1gFBVV95cUxNX1l0SVNwd2l6dk5VdE00OTY3cjhVYU5odXh0NWE0RFVQM3R3V1d4akZLOFlFVWV5clpBdXBUbEVVTkoxV3MtakFQRGZJUmRMT3pNTWZKZzFPVGtvVnZoaEVBZDR2dEQwczhaX2RtUk5mQjk1R3pESUQyZzZFRjVaNU13ajlsVE5EMWk2X0VxX083Z1RuYUpaUkVJUldkTTU5Q1FvZW45VUg3dmdBU1VvTkV3cllQODVkdnExTUdCTXl4bXNfY2I0SVBGWk5xUkF6NlF6Z1pB?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0030`
- Confidence: `0.6200`
- Edge: `-0.0035`
- Reasoning: John Fetterman appears to have an extremely low chance of winning the 2028 Democratic presidential nomination. The available evidence points less to a presidential campaign than to vulnerability in his own 2028 Senate reelection, alienation from key Democratic constituencies, and even speculation about a party switch. While he is a nationally known Democratic senator and could theoretically run, there is little sign of elite support, activist support, polling strength, or a plausible coalition for a Democratic presidential primary. The market price of 0.65% is already very low, and the negative edge is small, so no_trade is preferred over taking a low-upside no position.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.003,
  "market_probability": 0.0065,
  "edge": -0.0035,
  "confidence": 0.62,
  "reasoning": "John Fetterman appears to have an extremely low chance of winning the 2028 Democratic presidential nomination. The available evidence points less to a presidential campaign than to vulnerability in his own 2028 Senate reelection, alienation from key Democratic constituencies, and even speculation about a party switch. While he is a nationally known Democratic senator and could theoretically run, there is little sign of elite support, activist support, polling strength, or a plausible coalition for a Democratic presidential primary. The market price of 0.65% is already very low, and the negative edge is small, so no_trade is preferred over taking a low-upside no position.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Bob Casey vs John Fetterman: 2028 Democratic Primary showdown brewing? Rumors swirl | Hindustan Times",
      "url": "https://news.google.com/rss/articles/CBMi5wFBVV95cUxQZEVDcVg4eU0tNmdLbGNkRVNHeFQ5QVZodHQyRDA2OC1WZ3Z1dTJXTnZTbVNTb3FiM2RKMmR2QW11bnV0cF9FWlFxcVNndGVna21sN1hOSk05bHJ4SWdyVFNPQVJKTzltckF4NDYtZkpiRVlhb3RKWGFhZnRzMEYtVlVMZVM0UXlySWlzYVBQNFB3SjNQVkF0ZGprZ3lmV1BQV1lJU3hmNVZkVTRGQmlpZ1lwUHZTZVNHZmVlR0d3TXd4a3Ztb0Fhd1ViU3lYZGo2dkI3dFRqZ3ZQTC1SNlJpZXRhWXVCSG_SAewBQVVfeXFMTlRBeFc4ajY2TGtjaDRXa1dtX0hsX0ZjYktuTDMwNU5IeXE4ME9SbVV1b3FBelhaZ1djeGhSWlpvNmtsT3dXdHVnejRfenhEZVhoNlktMlJVRVZxTnJEYzFfQTlNX09hbmxrd3h1NGRfZG5BN2V6TXFjRUdSdG1TTHlKdDVZZXgyTDZ5bzJBTGx3SmZUc1JFT01yUG5WVlN4anEzUTBzWkRmeTJFT0JzaENKWVVyVnQ2NGZfNEdXSUswVWRUVHZIbXpoaGNKc0gzSUJiQXVWSjJyQllzZmJYd01LM29WMzBwQzEtUWo?oc=5",
      "summary": "Fetterman is prominent enough to generate 2028 speculation, though the focus appears to be Pennsylvania Senate politics rather than a viable presidential nomination path."
    },
    {
      "source": "news",
      "title": "Democratic Presidential Nominee 2028 Odds & Prediction Market - C...
```

## 83. Will Keiko Fujimori win the 2026 Peruvian presidential election?

- Top market ID: `947269`
- Condition ID: `0xc4c3dbcc37a957a817599b0bf9fb5bd6b62b19210b0f527fec57cb75c7ed150a`
- YES/NO price: `0.9995` / `0.0005`
- Duration: `87902 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/80dfd69e-08ec-4130-801d-4a7bab8b47db.json`

### Market Selection
- Selected ID: `947269`
- Selected condition: `0xc4c3dbcc37a957a817599b0bf9fb5bd6b62b19210b0f527fec57cb75c7ed150a`
- Selected question: Will Keiko Fujimori win the 2026 Peruvian presidential election?
- Matches top market: `true`

### Search Plan
- Keywords: `Keiko Fujimori, 2026 Peruvian presidential election, Peru presidential election 2026, Fuerza Popular, Peru election polls`
- Queries:
  - Keiko Fujimori 2026 Peruvian presidential election
  - Peru presidential election 2026 candidates Keiko Fujimori
  - Keiko Fujimori 2026 election polls
  - Fuerza Popular candidate 2026 Peru presidential election
  - Peru 2026 presidential election predictions

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Keiko Fujimori 2026 Peruvian presidential election | 10 | 28 | news:ok(15), reddit:ok(13) |
| Peru presidential election 2026 candidates Keiko Fujimori | 10 | 34 | news:ok(25), reddit:ok(10) |
| Keiko Fujimori 2026 election polls | 10 | 24 | news:ok(15), reddit:ok(9) |
| Fuerza Popular candidate 2026 Peru presidential election | 10 | 24 | news:ok(25), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Keiko Fujimori leads in Peruvian presidential race as vote count concludes - Al Jazeera | https://news.google.com/rss/articles/CBMitgFBVV95cUxNTlM3SGM5bWpsb0FmWlJyY25qQUxIT1Frd3JqVWtsSFdVTDctMDFELWVMX1VDa05iN0Ftb3dwT2pHRWxwUTNyZngwVzIxcGkyZzd2YXIteWRBZC1ScHhXbkFfaGp6d1VJQU52cnBYd2tDQzB4YXpBSWRvNUdORHVWWktlRUQ4bnhZcGJXYmdsdm53MFpnOTN0REJOSHlGQzMzazhRYzVqRTN1THE5OHE3NExaT0NoQdIBuwFBVV95cUxObHVyZTFnYU00UzVJbXVPNEptXzg3YlBMQXduWTlBakJPS3Y5MXFNT1FJSkJnRXRnUWVZczVvd3FSSkd4eUsyRzVpS1hRcnJFSl90LU1vWFZBZFZWNlk5SHdHV0gxdi1kZi1LTVVwLTA5TGpaTG1ka3NhYnRCb21IY09OLTlnTV9pZ2ZSemx5NzlpOThIc0VoVlZNWS1qXzJqY3ZWaG42bndlNFFUZXRMY1V0d3QtdjVrbkdv?oc=5 |
| news | Peru’s Keiko Fujimori wins presidential election, in latest victory for Latin American right - The Guardian | https://news.google.com/rss/articles/CBMiqAFBVV95cUxOSFRra1l6ZzJZclBXd2V6UzhEazl6RTZxc0xCWUpoMm9WOEFEQTZTelRlQUNNejNQSXpBaEItS1JPZ0Rla0UxNEdyM212Y2tUWEZnckF6UDZZMV9LZjFVa2hkWlAwZ3E3UzJFV3FwRExqckU5SGphd01Ddnc5NHV1WXppSWFEMU5qbFFtN2p6QXpoR1MwYWlhallpTThCVU43VmhrSG1kNzM?oc=5 |
| news | Peru: Fujimori declared winner of presidential election - dw.com | https://news.google.com/rss/articles/CBMikAFBVV95cUxNbDM2cFBmcFphcGM5Y1dfMTMzNWFQdG9vR0picUdVY3kzb250dHZkOXRybFg1c29HdC1acnNuNUlaN21yOWlENmYycjNPSnJJem1xcUhUMi1leUJJOTRJcThGaG5KMXlKTmdiM0dqd0s5RFVLblVxVDFlY2swMVItM3NBMGtoTW82ZlFBRnRxeWvSAZABQVVfeXFMTUJjMXhMY3hETnNKajJhN1hIRmxGbU55UjFabnFNajhSVUZ4cTZ0ZlNwTTc5cFpvUmdRUXNEZUJjX0dmZjlkMHppUFVBTWZ2aXNiTmdDWnFxRHNUS1VvcVJrNjd2aUNuOF9Hb25DOUxTX2oyUlQ2enBzcEN2ZVhpQUNGZ2xVVXEtb3pWOWY3ZjZR?oc=5 |
| news | Keiko Fujimori narrowly wins Peru's presidential runoff - Le Monde.fr | https://news.google.com/rss/articles/CBMiyAFBVV95cUxNakQySTIyNGpYRksyR0V0cVNjR3N5T0FhclVGOTZSYlpFWkExLW9jamJTdjl3dkpVSS1RRTl5U2p2WEZGeDRocV9hS0lzdWhKNm4yc3BrOXdfTWNIRV9OZTJpZDlnUHN3U3JuaVVuVjdKZ2JudnBqMmpEdkV6QU1zVmlRWTFwb05Mbm1oaXdTVmJ5QnFQc25wRzFHaFFkd3pCS2tGdHVSUEFXYTcxM1V5UVh0WHlremZoU3d4WXNqQUtHVDFJXzR1Nw?oc=5 |
| news | Dynasty daughter Keiko Fujimori wins Peru presidency on fourth go - The Japan Times | https://news.google.com/rss/articles/CBMinwFBVV95cUxQcktxVk1jUC1XUlhuWTM0Z2V6YVlCbmdYbVp0bjNFaDVOMnptRExubmNMVGFZc2p6dExUeFhhN0hZZ2NrYXZfaEhQVXNsSkFramNPdDZuQy1Temw2Ums5Und0Zy13emFFNW1DeDBFUVI1TmRCb2c2UTJhS2dWQm9FdlVOMHpiZHpWSDdtQzdFeS1ZRFhxYk05RlRFWjBIcms?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.9990`
- Confidence: `0.9300`
- Edge: `-0.0005`
- Reasoning: The evidence overwhelmingly indicates Keiko Fujimori has won or been declared the winner of Peru's 2026 presidential election, with multiple reputable outlets reporting a narrow victory, official-count completion, and international reaction. Remaining uncertainty is limited to possible legal or political challenges, fraud claims, or final certification issues. At a 99.95% market-implied probability, the price is already essentially fully efficient, leaving no attractive trade despite the event being very likely to resolve Yes.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.999,
  "market_probability": 0.9995,
  "edge": -0.0005,
  "confidence": 0.93,
  "reasoning": "The evidence overwhelmingly indicates Keiko Fujimori has won or been declared the winner of Peru's 2026 presidential election, with multiple reputable outlets reporting a narrow victory, official-count completion, and international reaction. Remaining uncertainty is limited to possible legal or political challenges, fraud claims, or final certification issues. At a 99.95% market-implied probability, the price is already essentially fully efficient, leaving no attractive trade despite the event being very likely to resolve Yes.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Peru: Fujimori declared winner of presidential election",
      "url": "https://news.google.com/rss/articles/CBMikAFBVV95cUxNbDM2cFBmcFphcGM5Y1dfMTMzNWFQdG9vR0picUdVY3kzb250dHZkOXRybFg1c29HdC1acnNuNUlaN21yOWlENmYycjNPSnJJem1xcUhUMi1leUJJOTRJcThGaG5KMXlKTmdiM0dqd0s5RFVLblVxVDFlY2swMVItM3NBMGtoTW82ZlFBRnRxeWvSAZABQVVfeXFMTUJjMXhMY3hETnNKajJhN1hIRmxGbU55UjFabnFNajhSVUZ4cTZ0ZlNwTTc5cFpvUmdRUXNEZUJjX0dmZjlkMHppUFVBTWZ2aXNiTmdDWnFxRHNUS1VvcVJrNjd2aUNuOF9Hb25DOUxTX2oyUlQ2enBzcEN2ZVhpQUNGZ2xVVXEtb3pWOWY3ZjZR?oc=5",
      "summary": "DW reports Fujimori was declared winner of the presidential election, a strong indicator the market should resolve Yes."
    },
    {
      "source": "news",
      "title": "Peru’s Keiko Fujimori wins presidential election, in latest victory for Latin American right",
      "url": "https://news.google.com/rss/articles/CBMiqAFBVV95cUxOSFRra1l6ZzJZclBXd2V6UzhEazl6RTZxc0xCWUpoMm9WOEFEQTZTelRlQUNNejNQSXpBaEItS1JPZ0Rla0UxNEdyM212Y2tUWEZnckF6UDZZMV9LZjFVa2hkWlAwZ3E3UzJFV3FwRExqckU5SGphd01Ddnc5NHV1WXppSWFEMU5qbFFtN2p6QXpoR1MwYWlhallpTThCVU43VmhrSG1kNzM?oc=5",
      "summary": "The Guardian reports Fujimori won the election, corroborating the Yes outcome."
    },
    {
      "source": "news",
      "title": "Keiko Fujimo...
```

## 84. Will Stephen A. Smith win the 2028 Democratic presidential nomination?

- Top market ID: `559657`
- Condition ID: `0xc8f1cf5d4f26e0fd9c8fe89f2a7b3263b902cf14fde7bfccef525753bb492e47`
- YES/NO price: `0.0105` / `0.9895`
- Duration: `132233 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/1285fa9e-1002-4bd7-9c4d-08d7ceeba0de.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559657`
- Selected condition: `0xc8f1cf5d4f26e0fd9c8fe89f2a7b3263b902cf14fde7bfccef525753bb492e47`
- Selected question: Will Stephen A. Smith win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Stephen A. Smith, 2028 Democratic presidential nomination, 2028 Democratic nominee, Democratic Party presidential primaries, U.S. presidential election 2028`
- Queries:
  - Stephen A. Smith 2028 Democratic presidential nomination
  - Stephen A. Smith 2028 presidential campaign Democrat
  - 2028 Democratic presidential nominee Stephen A. Smith
  - Stephen A. Smith politics 2028 election
  - 2028 Democratic primary candidates Stephen A. Smith

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Stephen A. Smith 2028 Democratic presidential nomination | 10 | 19 | news:ok(15), reddit:ok(5) |
| Stephen A. Smith 2028 presidential campaign Democrat | 10 | 20 | news:ok(15), reddit:ok(6) |
| 2028 Democratic presidential nominee Stephen A. Smith | 10 | 19 | news:ok(15), reddit:ok(5) |
| Stephen A. Smith politics 2028 election | 10 | 22 | news:ok(15), reddit:ok(8) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| reddit | Stephen A. Smith is no longer ruling out the possibility of a Presidential run in 2028 | https://www.reddit.com/r/nba/comments/1jtx8hn/stephen_a_smith_is_no_longer_ruling_out_the/ |
| news | Stephen A Smith makes strong hint at 2028 presidential run - The Independent | https://news.google.com/rss/articles/CBMirAFBVV95cUxQOVItdWRIR0VtN0pqMFJFZDZxUlF4NzFJTHVvZE0tLVBWZDgxTXhKVXNNdVVvTWVWRktYZzY3bWExVXA5clUyQno3cUNDeHlRXzdtb1FRWmZvd0V1SmVyRHY3bXEwVWs3aGJQLTdRTF9FVGZtcmtER09YZ3RzZFFtM2Z5RGZ5TWRFUHNSbXVna3ctZlNoTzJSMUpmNGxua2dMejU2eDRQbzBvcWtH?oc=5 |
| news | ESPN’s Stephen A. Smith ‘giving strong consideration’ to 2028 presidential run - New York Post | https://news.google.com/rss/articles/CBMisgFBVV95cUxPenlNajEwZ0hUYUN0b1NjeGxIX2VWY1ZjZkpZX29rbFR5SC1CZjdvTlF2OTY3N0xPb2VSNE56dklWMldLMG9ZWUUzTlJ6TG10WDZMRDlReFJlOG5HaEZzSURRQXBkYkJrT3NZR056b1J5SjU4VmwxNkVlODRMWXJleDlTWU1ETERXQXhnMm9aNzA0TGRJYmNXYThnZ3c4SnJmbm9QTGhWdWhqdFd6OEJCQkV3?oc=5 |
| news | A way-too-early look at 2028 Colorado Democratic presidential primary - The Coloradoan | https://news.google.com/rss/articles/CBMirgFBVV95cUxQMkNEcUFCYWpDZnBvWFZ0YjJrbm51Ylg2ZVpvVmk5VWJkbzdPZVA4dWNLdk5tV1NZVjNaRXVwWlViLWVKQ2NlV0ctNG0tTExtMDlhVS1kTTFFb2Q2cW91LWZxbzFsNVZsaGkzTzJ6VEh2SzZSRFF3TTBiZHlwc2lZMFpvdERvX1V3ZEFfb0pidVcwUHc5NWNzd1lhQ091bmFzMG9YaDdwMW1jMEJLM0E?oc=5 |
| news | Stephen A. Smith Wants To Take Part In Presidential Debates As A Democrat - Forbes | https://news.google.com/rss/articles/CBMi0gFBVV95cUxQT2VMdGxzV25meUtuMDFsT0FldUZPYllkTFBMYWl2azQtVXVEZGUzb1NXRDFTeDF2TzlDRFd3cjhhYXRPbFRQTWtqSWQ4bnFpaXYxWVUyN3Bxa3BFdjVsTW9kQmpBOHZuV0JQU2VPYmVnVGUzM3gwTWhOSFRwMTZ2TWFnUXpoU3Q2MGl6V2dDRFVEemQ3b0s0QU5fX05RNUkzVUdfSW1EU05fRm5kaTVyQURsOFJxQ1M3YkVlck5kTVZKV3I2M3BvOEQ0bGNZTmZGX0E?oc=5 |

### LLM Decision
- Action: `BuyNo`
- Probability YES: `0.0025`
- Confidence: `0.5800`
- Edge: `0.0080`
- Reasoning: Stephen A. Smith has generated publicity by teasing interest in 2028 and saying he would like to be on debate stages, but the evidence does not show a serious campaign organization, donor network, elected-office base, or sustained Democratic primary constituency. Several reports say he has downplayed or shut down the idea, and even if he ran, winning the Democratic nomination would require defeating established governors, senators, and national Democratic figures. The market price around 1.05% appears too high for the probability that he both runs a serious Democratic campaign and wins the nomination.

LLM raw output excerpt:

```json
{
  "action": "buy_no",
  "probability": 0.0025,
  "market_probability": 0.0105,
  "edge": -0.008,
  "confidence": 0.58,
  "reasoning": "Stephen A. Smith has generated publicity by teasing interest in 2028 and saying he would like to be on debate stages, but the evidence does not show a serious campaign organization, donor network, elected-office base, or sustained Democratic primary constituency. Several reports say he has downplayed or shut down the idea, and even if he ran, winning the Democratic nomination would require defeating established governors, senators, and national Democratic figures. The market price around 1.05% appears too high for the probability that he both runs a serious Democratic campaign and wins the nomination.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Stephen A. Smith Wants To Take Part In Presidential Debates As A Democrat - Forbes",
      "url": "https://news.google.com/rss/articles/CBMi0gFBVV95cUxQT2VMdGxzV25meUtuMDFsT0FldUZPYllkTFBMYWl2azQtVXVEZGUzb1NXRDFTeDF2TzlDRFd3cjhhYXRPbFRQTWtqSWQ4bnFpaXYxWVUyN3Bxa3BFdjVsTW9kQmpBOHZuV0JQU2VPYmVnVGUzM3gwTWhOSFRwMTZ2TWFnUXpoU3Q2MGl6V2dDRFVEemQ3b0s0QU5fX05RNUkzVUdfSW1EU05fRm5kaTVyQURsOFJxQ1M3YkVlck5kTVZKV3I2M3BvOEQ0bGNZTmZGX0E?oc=5",
      "summary": "Smith has expressed interest in participating in Democratic presidential debates, indicating some public openness to a political role."
    },
    {
      "source": "news",
      "title": "Stephen A. Smith Tells CBS News He Is Not Ruling Out 2028 Presidential Run: “I’d Love To Be On The Debate Stages Against Some Of These Individuals” - Yahoo Sports",
      "url": "https://news.google.com/rss/articles/CBMigwFBVV95cUxPWEhBZlVIZWpqNzRfUkJncWJjcjd4Z2Z2dEgtV2Zzd2huODhNUDJ3emhzT2ZlRVpFazFDQjRtaEFtVGYzZmE2cWh1R2Q1SEc0NWhxM3JXSVpVMVNxUUVxS2JpN05vTmdxWjRhTVVpaWRkaVhIY3UxWElhUXZRejFaZE1OSQ?oc=5",
      "summary": "He said he was not ruling out a 2028 presidential run and specifically referenced wanting to debate potential candida...
```

## 85. Will the Iranian regime fall before 2027?

- Top market ID: `663583`
- Condition ID: `0xbb4d51e6364066d92eb6f9b8413dd7193de70966736044463b205834805a1f3b`
- YES/NO price: `0.0950` / `0.9050`
- Duration: `58754 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/242159f1-7222-4f26-91cc-d2421a5b8fec.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `663583`
- Selected condition: `0xbb4d51e6364066d92eb6f9b8413dd7193de70966736044463b205834805a1f3b`
- Selected question: Will the Iranian regime fall before 2027?
- Matches top market: `true`

### Search Plan
- Keywords: `Iranian regime, Iran regime collapse, Iran government stability, Islamic Republic of Iran, Ali Khamenei, Iran protests, Iran political unrest, before 2027, 2026`
- Queries:
  - Iranian regime collapse before 2027 prediction market
  - Will the Iranian regime fall before 2027
  - Iran government stability 2026 regime change
  - Iran protests political unrest regime change prediction
  - Islamic Republic of Iran collapse odds 2027

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Iranian regime collapse before 2027 prediction market | 10 | 15 | news:ok(15), reddit:ok(0) |
| Will the Iranian regime fall before 2027 | 10 | 26 | news:ok(15), reddit:ok(11) |
| Iran government stability 2026 regime change | 10 | 33 | news:ok(15), reddit:ok(20) |
| Iran protests political unrest regime change prediction | 10 | 18 | news:ok(15), reddit:ok(3) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Will the Iranian Regime Fall Before 2027? - NEXT.io | https://news.google.com/rss/articles/CBMijgFBVV95cUxNSDdwNXdvTWRMV2JGMjg2WDI2LTlRcXZTNmxoTFprNzl1eFJaanJYMFA1Nm0yYjFraUNiQUNzeFVES1c1MGMxX1kya09zRmxNTmkwandCZXBNZWR5MmpMdmVqUHpvcUFPaVQtQ09maFY4NGJZZjBVaURqVmNjZ0Rmb3RkQmNlWFZ5ZTBlaTNR?oc=5 |
| news | Gold prices hit 13-year low after steepest quarterly fall since 2013 - Crypto Briefing | https://news.google.com/rss/articles/CBMinAFBVV95cUxNc2VyUnZMcXlZS2tENkdIZGs5ZkREcHI3Wk9LNzV6Ym9EbXNxMVJTeFZHaGxCRnU3ejJzRTVud3pmYmxnWTRuX3RoTlhXQ1pvYU44eHkwMUQ3dUlvZVhWdTFBLTBHZHBVQURZMllBWElZeTIzZ3hzYXRRYUFUdENkcjRQc1g5ODc2aTdEVmhmX3NVbk5mUEY0OWhyaVM?oc=5 |
| news | Iran judiciary highlights public concern over hijab regulations amid unrest - Crypto Briefing | https://news.google.com/rss/articles/CBMipgFBVV95cUxNVFlDYUlRZDVZRUtFTEQzRVQ2LVRaZnR5Qkpmc2tGcHV4R2I0VTVUV2JBMjJrcGhjRGtYdS1oV0R4M3ZCdzV5ai1idzExcUpPU2R5dVdnZUJQQktGZGdzR05nS0cxNWNJTnFnWjNHUmhpU3ZFdDY1S1FCYnhKWXFnYUpIc050bVkxcjZ3SnAtSWRjSmduTEVCUDVxUzAxS28tQ2hRcGdB?oc=5 |
| news | US-Iran Prediction Markets: Odds & Picks (2026) - Covers.com | https://news.google.com/rss/articles/CBMicEFVX3lxTE1TZ1BPWVJuVUJ1a3dId2UwRTA4dFZQdVJsTTFEMDJmYnhxclFiX1pqQjJ2SWpoTWNrMjg2T0xWYTcxaElBa3pQLTVNYktvYUxsOEtXWF9xMEY4R295UkZzRlppMzc1QWE1QjBUV1F1MVQ?oc=5 |
| news | Markets forecast a Khamenei exit before 2027 - Kalshi News | https://news.google.com/rss/articles/CBMickFVX3lxTFBDZThCNHN2eUdBeml4eDE4LVFXNXZNbElXbm5lRE5XSkFrV2JYTDlkMWt2NFlTSWFWaS0zTHNfMVVyUGN2ZWl0WWZEQ2Z6c2stcmFoM0FjcG9tejd1cXBhandPUXBhQm1RRDFWQVVsSmFHUQ?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0800`
- Confidence: `0.4200`
- Edge: `-0.0150`
- Reasoning: The market implies about a 9.5% chance that the Iranian regime falls before 2027. The evidence shows elevated stress on the regime from war risk, sanctions, succession uncertainty, and recurring protests, but most cited items are opinion or scenario analysis rather than concrete signs of imminent institutional collapse. Iran’s security apparatus, fragmented opposition, and institutional redundancy make near-term regime fall difficult. A modestly lower probability than market seems warranted, but the edge is small and uncertainty is high, so no trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.08,
  "market_probability": 0.095,
  "edge": -0.015,
  "confidence": 0.42,
  "reasoning": "The market implies about a 9.5% chance that the Iranian regime falls before 2027. The evidence shows elevated stress on the regime from war risk, sanctions, succession uncertainty, and recurring protests, but most cited items are opinion or scenario analysis rather than concrete signs of imminent institutional collapse. Iran’s security apparatus, fragmented opposition, and institutional redundancy make near-term regime fall difficult. A modestly lower probability than market seems warranted, but the edge is small and uncertainty is high, so no trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "The Iranian Regime Could Fall",
      "url": "https://news.google.com/rss/articles/CBMibkFVX3lxTFAzVWpNbXpGWm93R2JmTmtEUlRUWDRJQ053Y0g2M1c5ZldxbGFka2FEU2JGeU5xdkFVb1p4UTdqSEZfSjZYTUNTeUw2Z3R6QXlHS2QyQ3FaMzZqeldUaWNPNkx0WDJSLWU0NW9Wek9R?oc=5",
      "summary": "Foreign Affairs frames regime collapse as a plausible scenario, suggesting external conflict and internal weakness may be increasing pressure on Tehran."
    },
    {
      "source": "news",
      "title": "‘Regime fall is inevitable,’ Iranian academic says as war enters second week",
      "url": "https://news.google.com/rss/articles/CBMiakFVX3lxTFBEYUNvR1lBMHlvZFZZYWFHR1M4NHMzUlZOT1F4Nml6Zk9xWW5INVJ2bFJNbzFkVFVOOXBVYWlkTGk1eU5reEt5RXVSc1F5cVRPZFNpRUJ4a2NfM2JqVFkzTVc3SEN5Z2ZObXc?oc=5",
      "summary": "The Jerusalem Post cites an Iranian academic arguing that regime collapse is inevitable amid wartime pressure, indicating some observers see a heightened risk of destabilization."
    },
    {
      "source": "news",
      "title": "Markets forecast a Khamenei exit before 2027",
      "url": "https://news.google.com/rss/articles/CBMickFVX3lxTFBDZThCNHN2eUdBeml4eDE4LVFXNXZNbElXbm5lRE5XSkFrV2JYTDlkMWt2NFlTSWFWaS0zTHNfMVVyUGN2ZWl0WWZEQ2Z6c2stcmFoM...
```

## 86. Will Zohran Mamdani win the 2028 US Presidential Election?

- Top market ID: `561256`
- Condition ID: `0xf05b4b55336a4c1c7b44c726911d2b559732cff7bad339084de86ae364dc85f6`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `58227 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/acffea12-eae7-4c15-a4f9-a4f83fb0f75e.json`

### Market Selection
- Selected ID: `561256`
- Selected condition: `0xf05b4b55336a4c1c7b44c726911d2b559732cff7bad339084de86ae364dc85f6`
- Selected question: Will Zohran Mamdani win the 2028 US Presidential Election?
- Matches top market: `true`

### Search Plan
- Keywords: `Zohran Mamdani, 2028 US Presidential Election, Democratic presidential nomination 2028, US presidential election 2028, Mamdani presidential campaign`
- Queries:
  - Zohran Mamdani 2028 presidential election
  - Will Zohran Mamdani run for president in 2028
  - Zohran Mamdani 2028 campaign
  - 2028 US presidential election candidates Zohran Mamdani
  - Zohran Mamdani Democratic nomination 2028

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Zohran Mamdani 2028 presidential election | 10 | 15 | news:ok(15), reddit:ok(0) |
| Will Zohran Mamdani run for president in 2028 | 10 | 15 | news:ok(15), reddit:ok(0) |
| Zohran Mamdani 2028 campaign | 10 | 22 | news:ok(25), reddit:ok(0) |
| 2028 US presidential election candidates Zohran Mamdani | 10 | 15 | news:ok(15), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | ESPN host warns Zohran Mamdani’s rise could hand GOP 2028 election - NJ.com | https://news.google.com/rss/articles/CBMipwFBVV95cUxOYUMxakVBQWZZa2sxWXVYNVBpYTJSTFl4ZzVvSUNBdnotTkNNaWgyLVNCaGhBV0FuOXFmMnNHQjNIU1otTndnbnlCakZlM3pHdFlPR1VITWQ4NXNVdmlmZERpcFJwaDZPZndWaWJZMTNLNi1PdUhhSW9Gczd3VXc4MVdYS0tuUzlpNUtQVEZ1Rm9fYnlkWm1uNXo2aGhKUWh3R0RpZXpIUdIBuwFBVV95cUxPOEVuanhjSXJsMnhtcnNGcjQwU2NTd0dsZHZBS0F5MlczRm12Wk03MHV2MDBmczRld3NmNDNGTTNla0p3c21jekwtb2NGOW5CUFVJQnVKdTdTdXN3MXhaeHI1SjBvTlVKSmdNY0hzeFgtNkg3YWdTaTVmUHVIV2tLNF9IOEdSbG5tSkVqSzV1MjJDMXFSN1ZXMmRFR0VyQ0I4ODJjckR5T3drak4wbHQ3WEwtQjU3b3pMa2pN?oc=5 |
| news | Has Kamala Harris formed a ‘power pact’ with Zohran Mamdani? Report claims private call signals 2028 positioning \| Hindu... | https://news.google.com/rss/articles/CBMijAJBVV95cUxNREdJejRoNTFQblVpa0tNLXBhbjFlblJUSnVJcXBldU1VYkR0V1owUW5CRWp3eVlPNE1YcmxIdFpVVG5RRFBEZmhxYjRoSGw1VkEzenRTSkVkRmlmNEpfaHZhVlI5ZU5NdVdHT2Q4bzlHUlBSSFkxSi1GbmxVY292LXdfVW9sbDdnM18xYUIzbmUzRVc2UDBYc0pHeFJZV3NZUFJ2MnFwX0c1NWJkaXUzV2diNWUtZS1mcGZ4d1lFbV9yWVhiTFNiVkZJaVBJRnByYXZyM3hNSlYtUGVhVUVTS3BITDBydUhRZDBXZFNndWo4Vlg1c1Vqd3FWcFRGMjdxNVFxVHVHYnRDN0xq0gGSAkFVX3lxTE5LNEQ2VHBnNS1vdnRNSWZZS3VjS0lFT3B3WFFmZ1g1U3Q0U3ZOMDJjSTNMc25qYkRJZUY2cnpBTzB6WVR2VFNGVmtZdUw0S1NNZ2FTNDhHbDA4S1NtU3JZYkhsVzBPUFR0eWRLS1ExMlUxX0tGZUxHdzF4TllBNGswMjZONVJ0eWF3SW84bTVFejJicjBwSmhvOEV0VkMySGRxZGZmY2xoS29rTDZaQUlSc1NJWWN1VEJiZHdEZ29RTGRxVE0wcVJscU5qUzhwcWQ3UXVmTzcwcEhTZkRROGl3RzlsVmw4TDJDSDNpQkQ5d3ZsU0lOQ2FNYk5yNzZQMWR3VkV0RDBMNzhXQmRLc3ltOUE?oc=5 |
| news | Why Zohran Mamdani Just Made the Case for an AOC Presidential Run - The Nation | https://news.google.com/rss/articles/CBMifEFVX3lxTE9nYnJHTmFfQWo3aWhYdnBlSkJQNDdwcXlwemtFenBIYlZQaXV1bU1jdGVsTEoycVFDcjRHSk9GNG42dW04NkhpSkt2UVl1LU9ib1gyRkFjT2l5cVNYcEFjOGZuVElla09Sek1sN2R2ZXAxMW94VmlRMTljc3TSAYQBQVVfeXFMTWdHaU5nV0VJd2RvODFUS0ZCeDU5TlZvcURBRWRJZ0UtVzdEODRtVEFaNWtvbzlRTHRPdkFUdlJDRnVrRWlsUkRaQ0JQcXdWcTdFUy15QmlUZE9PN2dmekNLQUZiZHI2Zl93Q21OWFFOWmQtT0h3WkNIelc5c011cHI0MllQ?oc=5 |
| news | Report: Harris calls Mamdani, meets pro-Palestinian activists as she weighs 2028 bid - The Times of Israel | https://news.google.com/rss/articles/CBMiswFBVV95cUxNNGdRMXNrS2N1VzVEZlFCZnhUNFNfcmV4TzNrS09rS1lCZVZRVWZPSjNaWEVaTHNjYjNHR1VZampVUEFhMl9sRG8zQlAzcllsa0ZGTENnUUxiUUdTMVF0U3NPOFh1c3BMSG5OdFFITVBIaGhoWVoxZFZSMnNCNzNna3VnbDBfVEtoZWZmRU0xaEhTVjQ2NGozTVFTV24za2tJS3RTSG96RzYxUEhzX0JPUHR6VdIBuAFBVV95cUxQZ25YcDRqQ3ViREYzMUM1Ym9UalI5ZGI5d3Noa25fc1NyMl9sQ3BlRER3c2RCVVNOc3RKODQ2Vkx1NTRQQTYwdFVRd05LYkdtNDlyRXN3d3F3UWxfMmZRd01BLTJINk9Md2tVcFNWTHlDSk9lblBLN0h6T3p6SWZyZm5vblhmbl9obFcwaUkwR2U2RzVhZ01NR0w4RWdMaGxoTFhMUE1Xck5jbnU3VWRPbXphSTdDTS0w?oc=5 |
| news | Mamdani confirms Harris phone call, says she’s been ‘in touch’ as speculation swirls over 2028 White House run - Washing... | https://news.google.com/rss/articles/CBMiogFBVV95cUxPXzJUZDNLc0JuclFCa21lTlJXbHZBY1BISVVGVXR2bUVjSEQtTWZGVmNWZ0JTRl83YUhpc2pqMFllYVRNazRTLXEwdGt3cFR3ZUpBaS1ubHdMb1dGbHZ0NnFYVFl1WXh4MGUxX3BzeDluUF91WmNqT3kwYXB0MVF0b3c0RHM2a1Fjb21pTVFIMmpvRnk3aVFIcW8yUTlkLWxhaEE?oc=5 |

### LLM Decision
- Action: `BuyNo`
- Probability YES: `0.0001`
- Confidence: `0.9200`
- Edge: `0.0064`
- Reasoning: Mamdani is being discussed as an influential progressive figure in 2028 Democratic politics, but the key issue is constitutional eligibility: he was born outside the United States and would need a constitutional change to run for president as a natural-born citizen requirement applies. A constitutional amendment before 2028 is extraordinarily unlikely. Most evidence points to other Democrats courting or responding to his influence, not to a viable Mamdani presidential candidacy. The market's 0.65% yes price appears too high.

LLM raw output excerpt:

```json
{
  "action": "buy_no",
  "probability": 0.0001,
  "market_probability": 0.0065,
  "edge": -0.0064,
  "confidence": 0.92,
  "reasoning": "Mamdani is being discussed as an influential progressive figure in 2028 Democratic politics, but the key issue is constitutional eligibility: he was born outside the United States and would need a constitutional change to run for president as a natural-born citizen requirement applies. A constitutional amendment before 2028 is extraordinarily unlikely. Most evidence points to other Democrats courting or responding to his influence, not to a viable Mamdani presidential candidacy. The market's 0.65% yes price appears too high.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Mamdani weighs in on changing the Constitution so he can run for president",
      "url": "https://news.google.com/rss/articles/CBMiswFBVV95cUxNNjJvcHdCdU1rcDQ0bVY4S3BrSVNROE1ndEh6YllVX3V2dnp2WjVnV2RDd0ZISi05U3gtYWNlQlhFM01CTy11OG9wZDhDQmhyS0Z2STVfTUxyWC1ZN0ZaVTdWV3AtUFg1ZWhudy1wWnhRTEotcklPRWFQdUhjbmo5amgzMDJuM0ZXa1BqWGN0WGlYZDRlOVlUdU92QjhHOThtbi1URi05TVhrTHlMTm4yYnZVTQ?oc=5",
      "summary": "The need to discuss changing the Constitution indicates Mamdani is not currently eligible to run for president under the natural-born citizen requirement."
    },
    {
      "source": "news",
      "title": "Analysis | Mamdani views 2026 House endorsements as a 2028 test",
      "url": "https://news.google.com/rss/articles/CBMioAFBVV95cUxOTUxKcUZtUW16MFBTT0ZkRkQ0RmtMRUh3WDVYLVYtUkV0ekdQT0ZsR29WOVoyeGxGSmctOHRreEViSEJKQmk0MlhlTmNtY1VrVWpnX2NfZUZrWUQyTGdMWmJRTTVwZFZZZW9IUkJURXR2Z0Zma3lvTmIzaDBLM2pXaXB2QUU3RHRmZnJrdnRJZl8zZU5DbGVXR0NRVTUxZ2Y3?oc=5",
      "summary": "Frames Mamdani as a political power broker testing influence through endorsements, not necessarily as a presidential candidate."
    },
    {
      "source": "news",
      "title": "Kamala Harris reaches out to Mamdani, anti-Israel progressives as polls show her leading 2028 Dem prim...
```

## 87. Will Greg Abbott win the 2028 Republican presidential nomination?

- Top market ID: `561983`
- Condition ID: `0x214093035e429b91df322bd20c55d9f611f741f67472a63f7623a9afc0cffa57`
- YES/NO price: `0.0095` / `0.9905`
- Duration: `72705 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/f94dc4a0-0a3d-4d15-afa5-99f2bfe9aa06.json`

### Market Selection
- Selected ID: `561983`
- Selected condition: `0x214093035e429b91df322bd20c55d9f611f741f67472a63f7623a9afc0cffa57`
- Selected question: Will Greg Abbott win the 2028 Republican presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Greg Abbott, 2028 Republican presidential nomination, 2028 GOP nomination, Republican primary 2028, US presidential election 2028`
- Queries:
  - Greg Abbott 2028 Republican presidential nomination prediction market
  - 2028 GOP nomination odds Greg Abbott
  - Will Greg Abbott run for president in 2028
  - 2028 Republican primary candidates Greg Abbott
  - Greg Abbott 2028 presidential campaign news

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Greg Abbott 2028 Republican presidential nomination prediction market | 10 | 15 | news:ok(15), reddit:ok(0) |
| 2028 GOP nomination odds Greg Abbott | 10 | 15 | news:ok(15), reddit:ok(0) |
| Will Greg Abbott run for president in 2028 | 10 | 21 | news:ok(15), reddit:ok(6) |
| 2028 Republican primary candidates Greg Abbott | 10 | 25 | news:ok(15), reddit:ok(10) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Republican Presidential Nominee 2028 Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxQdUx0eFBhRGhYdWNMbVBQWDlfUnhJbHB3Z0tSY2dmSHlEQU52dWFBRUlTU0dEcnZhMzRwRC1LRm1udUFMQXRfeHdfU19YMXJoN1hNU01SZVB0TzdXRXRYNUhQVlhkbDdXRUg4NVJsNGtCZ0FYb0ZuZ3lhbElPS25CcXJFa1JJd00?oc=5 |
| news | Texas Governor Election 2026: Latest Polls - The New York Times | https://news.google.com/rss/articles/CBMiiAFBVV95cUxPVVRSQVJ4aDZHaktLVThoTXRuTnBIZEZEeFR5c0NkZnNycjNHM2VBbUt4UHRfZW8xQ3pkVnVMTmI1LVB5c1U2X1NqdEE0dzVKT3l4Rk1Tbk1YZ0lfR1ZEaF9jbHlLZXJqNkhqbGd0X2Y5SXJHRHY4TnlmQUxLa0FaSWtjV1VoQmtr?oc=5 |
| news | 2028 presidential contender makes apocalyptic midterm prediction for Trump, Republicans - Yahoo | https://news.google.com/rss/articles/CBMinAFBVV95cUxQaVo5bmtKYnNDS09oTW5IbEgxYlgyV1A3ZElpdkVDV3NiUTZfdXdhZXhBaThTRjl0VkpTdTZlYVFzb0hGNUMxdUFLV1Q0cFdqbXlmaU1lVmwxR25TWWI1R2lZZFJWaVJkbzRLcFVSbU5OSG9ZeHlGbWZ2SUNIZWdJTGl2RlVDZzVyTll5MzhCaHNWam8zaTlLTnZZa2E?oc=5 |
| news | Rubio takes commanding lead over Vance as preferred Republican candidate in 2028, poll finds - Yahoo | https://news.google.com/rss/articles/CBMiiwFBVV95cUxQZi1hUF80eWJTV0drVXU0WWFYb05vbTQxdF83OEVkbTFiMGF5QzJXLTNkREdDbkhqNTVFLWpKb1pVSmtUTkhhR1g3SVRQMElRVXFpdU43U0ZGUVJubVY5SkVOczRBOTI5Y0tfNG9JTktoMGdBZWNaNFJNNDQxako1MXhlNjlJdWxBT0xV?oc=5 |
| news | 2028 Republican Nominee Odds for President - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxNSWc4eWU4d3p5UDMyWUtNTlA0eUlIMktvQkJVaE9KaXhCMXZkU29yRzFKc0NhOUstUHhJdDc4aE9USlBLTGhNMUJjNlV5WXBXZWNxT25NTFpVbEZFa1Bydk5XU05hcnQ3ZzZ0Ri1lcW94Uld0VjRZS0F3UTM3WUhMSzRrSQ?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0040`
- Confidence: `0.6600`
- Edge: `-0.0055`
- Reasoning: Abbott has the profile of a major red-state governor and has occasionally been discussed as a possible 2028 candidate, but the strongest recent evidence is that he confirmed a 2026 fourth-term run for Texas governor and explicitly ruled out a 2028 presidential bid. Early 2028 GOP attention and polling appear centered on figures such as Marco Rubio and JD Vance, not Abbott. His true probability is likely below the market's 0.95%, but the absolute edge is small and the event is far away, so no_trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.004,
  "market_probability": 0.0095,
  "edge": -0.0055,
  "confidence": 0.66,
  "reasoning": "Abbott has the profile of a major red-state governor and has occasionally been discussed as a possible 2028 candidate, but the strongest recent evidence is that he confirmed a 2026 fourth-term run for Texas governor and explicitly ruled out a 2028 presidential bid. Early 2028 GOP attention and polling appear centered on figures such as Marco Rubio and JD Vance, not Abbott. His true probability is likely below the market's 0.95%, but the absolute edge is small and the event is far away, so no_trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Inside the RNC: If Abbott is going to run for president in 2028, it starts now.",
      "url": "https://news.google.com/rss/articles/CBMikgFBVV95cUxNeFh4ZWRpYUg5M2RtcTZrd1F3NVZvekQzeHRtWnUwcmFOOWxQNVQ1ME4xcGZycTFLdzRPMHpuN09kZHdfeVBCYjZudElseTJwb05XRGVlSTNiTWl3c2FMendKQk9hZ1JDU3FXZ2o1cl8xVkJZaklSVDVLMk5MZmVVeER2YTJKc01vWEg2eEFrSkNrZw?oc=5",
      "summary": "Abbott has been treated as a plausible future presidential prospect, and national party events can serve as early positioning opportunities."
    },
    {
      "source": "news",
      "title": "How Texas’ Greg Abbott Emerged as a Powerhouse Governor",
      "url": "https://news.google.com/rss/articles/CBMikwFBVV95cUxNOEc2bEZNV0N3MW9RaHhmY29iYUNXc0V3N1BlM1RzNHktTUpUVXhXb1pqY0ptQnhLU3dvNE1GUUlRbkM3U1Q5Y1dCMUtfNklQcFRsN2szcm9BbjNQLWJxRllpNTN4Ym42MERSRVRpaV9WTXB6TGlNSVJJdlNRVmFqQ1RDS3BxdXZvN19kR1ZSeUJRZDg?oc=5",
      "summary": "Abbott is a nationally known Republican governor of a large conservative state, which gives him a credible baseline profile."
    },
    {
      "source": "news",
      "title": "Trump removes key hurdle to Ted Cruz or Greg Abbott running for president",
      "url": "https://news.google.com/rss/articles/CBMiugFBVV95cUxOZ2VHcTU2VG1mT3pCOWphZndNNUYtNHprTkh1Sm9GUlBnVC1RbXFkS...
```

## 88. Will Josh Hawley win the 2028 Republican presidential nomination?

- Top market ID: `561988`
- Condition ID: `0x4d4bceee5f59f75230c6438f69fc913a6da7afa4098ce0734655045c02a730fc`
- YES/NO price: `0.0085` / `0.9915`
- Duration: `84210 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/bed4c813-59e2-4f78-82ed-cca7611eb9af.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561988`
- Selected condition: `0x4d4bceee5f59f75230c6438f69fc913a6da7afa4098ce0734655045c02a730fc`
- Selected question: Will Josh Hawley win the 2028 Republican presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Josh Hawley, 2028 Republican presidential nomination, 2028 GOP primary, Republican nominee 2028, US presidential election 2028`
- Queries:
  - Josh Hawley 2028 Republican presidential nomination
  - Josh Hawley 2028 GOP primary odds
  - 2028 Republican nominee prediction market Josh Hawley
  - Will Josh Hawley run for president in 2028
  - 2028 GOP presidential nomination candidates Josh Hawley

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Josh Hawley 2028 Republican presidential nomination | 10 | 19 | news:ok(15), reddit:ok(4) |
| Josh Hawley 2028 GOP primary odds | 10 | 16 | news:ok(15), reddit:ok(1) |
| 2028 Republican nominee prediction market Josh Hawley | 10 | 15 | news:ok(15), reddit:ok(0) |
| Will Josh Hawley run for president in 2028 | 10 | 22 | news:ok(15), reddit:ok(7) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Succeeding Trump: 6 Republican potential presidential hopefuls to keep your eyes on in 2028 - Fox News | https://news.google.com/rss/articles/CBMitwFBVV95cUxPbEFJNURjNkZTS0J2VnU2WkxycEZITWlmR0lmRmFXUDFjeTQxNXVlVll2ZDJwX2EzY3pnUkprSXZHbHQ3VUx6Mk1GcmFLR3JQVy1Tek9LTEJvbmpKS2hfLVlkWUtnc1BsSkdLZVVvME4tMjlLM0EtY2tSRkpuRmlCbVR2MHJEek56dlcwSDQ5WGc3NC13RExDWkU2cThiWlZhMTI4SzFfUkVyWnF4TGFBWHdDSHppVTjSAbwBQVVfeXFMTnJMdlVQUm1IU0tTRGhXc1ZPaWRTZEhSWk9tM09wY3FzaVFjTXE5aDJDdU5iNUZQbFBfR0JtbWppY0FvdDZDbncwcVpmR05YY3FlWDgteTdxSzEtX0c1UzdCYmtWUzhINTlzSWxFeWhsY1dWUTFwT2ZKcHAxNC1nZkt0cUlvcmNSVk44SVVWQVA0aTk0UkhBM2lmNjdudnIxanp0OUo1UEF1NGp2T0ViaFJaMEtSdjhTWXZRYzA?oc=5 |
| news | Sen. Hawley's moves toward 2028 bid annoy White House - Axios | https://news.google.com/rss/articles/CBMiZkFVX3lxTE9JWmZ0MzFfWkdXUUFJX3ltZE9GclRiM3BDdVZ4RWRlX3YzTTJldXFfdDlxRlYwUklfTXAxWWpVei1hS2pXTVUyd3B6Q1MwSU5DVngyZWlPNE1udTgwOEFoVU9COFVFUQ?oc=5 |
| news | The road to the 2028 GOP nomination: Vance will be extremely difficult to beat, but someone will try - Washington Examin... | https://news.google.com/rss/articles/CBMimwFBVV95cUxNYkZfOGZTcTd4T0VtSHdyMndwbkZ2THR1MFFkQm9Wb1dHaVZpV1pERzAwRjRQdHA2Szg2S05CbkltWm1KelRaZmlua3FULVFISzhYUFlQRUdzc0stNzdQQ0o1bGVRdXBydU9SZVhMNkpkdm5lZE1WcnFpMlB0VGZ4OUFpOGtVRUd1d2JOTjM3RXdzMF9ibDhFV3VBdw?oc=5 |
| news | JD Vance Gets 2028 Polling Boost With Republican Voters - Newsweek | https://news.google.com/rss/articles/CBMihgFBVV95cUxPN1l6MU55SDloc01rT0F4VUZnTko2d0JOdDBfUFBTXzFRc2dRakk4czJ2SFJiZGlnSG1mSG5jWkpvTTRTTExrS2pNU08xQVh0ZEw4eWdhRkZTLWlpQ0dhamdobUdVc0NSQmR4ZlNoVVlaQ3d4czk5ckVvWThPU2pNX1B5Mmhudw?oc=5 |
| news | 2028 Republican Nominee Odds for President - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxNSWc4eWU4d3p5UDMyWUtNTlA0eUlIMktvQkJVaE9KaXhCMXZkU29yRzFKc0NhOUstUHhJdDc4aE9USlBLTGhNMUJjNlV5WXBXZWNxT25NTFpVbEZFa1Bydk5XU05hcnQ3ZzZ0Ri1lcW94Uld0VjRZS0F3UTM3WUhMSzRrSQ?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0150`
- Confidence: `0.3500`
- Edge: `0.0065`
- Reasoning: Josh Hawley appears to be taking some early steps consistent with a possible 2028 presidential run, and he has a recognizable national conservative profile. However, the Republican field is currently dominated by JD Vance, who benefits from vice-presidential status, apparent Trump support, and early polling strength. Hawley’s chance is probably above the market’s 0.85% price, but the absolute probability remains very low and the evidence is too early and uncertain to justify a strong trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.015,
  "market_probability": 0.0085,
  "edge": 0.0065,
  "confidence": 0.35,
  "reasoning": "Josh Hawley appears to be taking some early steps consistent with a possible 2028 presidential run, and he has a recognizable national conservative profile. However, the Republican field is currently dominated by JD Vance, who benefits from vice-presidential status, apparent Trump support, and early polling strength. Hawley’s chance is probably above the market’s 0.85% price, but the absolute probability remains very low and the evidence is too early and uncertain to justify a strong trade.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Sen. Hawley's moves toward 2028 bid annoy White House - Axios",
      "url": "https://news.google.com/rss/articles/CBMiZkFVX3lxTE9JWmZ0MzFfWkdXUUFJX3ltZE9GclRiM3BDdVZ4RWRlX3YzTTJldXFfdDlxRlYwUklfTXAxWWpVei1hS2pXTVUyd3B6Q1MwSU5DVngyZWlPNE1udTgwOEFoVU9COFVFUQ?oc=5",
      "summary": "Reports Hawley is making moves interpreted as positioning for 2028, suggesting he may be a real potential candidate."
    },
    {
      "source": "news",
      "title": "Josh Hawley bats down talk of 2028. But is he setting up a run for president? - STLtoday.com",
      "url": "https://news.google.com/rss/articles/CBMiqAFBVV95cUxQSWpzcVBMTnJnem9qY0xGY3RoTHcwaDZBWTVSemdYT0s0OEpQWnZlUWcyN2dRVktUNVhPRk1OMnMwTUJkYjY3R3RROUR0NE9yRkRDTmtRRlVBdnM1U3pZTEpDTVh4LXdFZjIzcWlMSnBrMF9oMmxwaktzSF9CSmtWZFhKbnZNLXJ6eUhNVjZ3Tld1bmcwY281V1FacHYtY1NYSkdlRWxCdVA?oc=5",
      "summary": "Local reporting notes Hawley is denying 2028 talk while still appearing to build a national profile."
    },
    {
      "source": "news",
      "title": "Who Might Run for President in 2028? The (Very) Long List. - The New York Times",
      "url": "https://news.google.com/rss/articles/CBMijwFBVV95cUxPMmVkZi1DUlctX3Fuc3Z6TktxTnN0b1BIQ0tzODNuVFlVdnJCRE1EeXpVTkZ6QjZKd1NkRnEybmU4X2dQRGFTMUVRRTEzZkNjVWpaamhwZXRUTGJJalhPbjk1aGtuSlJuQ0...
```

## 89. Will Matt Gaetz win the 2028 Republican presidential nomination?

- Top market ID: `561991`
- Condition ID: `0xf2cea45ec282af4f302d2ab85ede73678cd692ebf8c3ab6d52bfa5e19f44c553`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `71767 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/b12f67b5-ec89-4dfd-acc3-e036f8cbca5a.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561991`
- Selected condition: `0xf2cea45ec282af4f302d2ab85ede73678cd692ebf8c3ab6d52bfa5e19f44c553`
- Selected question: Will Matt Gaetz win the 2028 Republican presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Matt Gaetz, 2028 Republican presidential nomination, 2028 GOP nomination, Republican presidential primary 2028, Matt Gaetz presidential campaign`
- Queries:
  - Matt Gaetz 2028 Republican presidential nomination
  - Matt Gaetz 2028 GOP nomination prediction market
  - 2028 Republican presidential primary Matt Gaetz
  - Will Matt Gaetz run for president in 2028
  - 2028 GOP presidential nomination candidates Matt Gaetz

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Matt Gaetz 2028 Republican presidential nomination | 10 | 17 | news:ok(15), reddit:ok(2) |
| Matt Gaetz 2028 GOP nomination prediction market | 7 | 7 | news:ok(7), reddit:ok(0) |
| 2028 Republican presidential primary Matt Gaetz | 10 | 20 | news:ok(15), reddit:ok(5) |
| Will Matt Gaetz run for president in 2028 | 10 | 26 | news:ok(15), reddit:ok(11) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | JD Vance for president in 2028? It starts with MAGA voters — and Trump - Yahoo | https://news.google.com/rss/articles/CBMilAFBVV95cUxQbVRxVzY1OVZHaHNmUXh4Yk1teUNTeFJKWWwwVDh5Q1diVE5GMVRJRldyeTN0MWZMMjZqWWJ5ZWhyaTZNTUVhb3pLMDBsNFV2QlBvQjBIRS1EYXlZdktLbExaRmtUc1c2MDdxV3prUlhoQk4zUEVIem5qMHd6VUVSQko5cElPV0dhX0JrZFBoLTJVWERs?oc=5 |
| news | Trump Keeps 2028 Republican Primary Field Open - Real Clear Polling | https://news.google.com/rss/articles/CBMinAFBVV95cUxPa21XNzRhWm0wemdyVktqWnF0SnppcGRQNkZwOW5qV2NCVHJjSnNEX3hNbDlzQVl6dUdfZ25FNndnMy1wN2dXaGpZZEtKZ19NaDNQRkNtSkN2aUp6czY1d3dORThBa1BvUmVFZ1A4YlZwYWhlMWw3WUltS2RrVzY2RGdSQTRZOWNfRE4xYzFCYTRNOGU4SEZfRGFVNnY?oc=5 |
| news | 2028 Republican Nominee Odds for President - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxNSWc4eWU4d3p5UDMyWUtNTlA0eUlIMktvQkJVaE9KaXhCMXZkU29yRzFKc0NhOUstUHhJdDc4aE9USlBLTGhNMUJjNlV5WXBXZWNxT25NTFpVbEZFa1Bydk5XU05hcnQ3ZzZ0Ri1lcW94Uld0VjRZS0F3UTM3WUhMSzRrSQ?oc=5 |
| news | Which 2028 Presidential Wannabe Had the Best Year? - Politico | https://news.google.com/rss/articles/CBMiogFBVV95cUxObndyUUxPVjBOT1M4V3M1ckJyb2k1TERYblBKc3AwaTVmd0wzbFZWakZGbkE4ak9YckFtYUhJMFQtN1Nsbm8zX0UtT3RhREVPNjRDY09hUm5TX3RVLU51Q0JPNGJNTUpJUkRSakY5ejljWFJicF9tNFVaUmtjQzk0Mnp6aFJqQkc4VHh1Nl9PWXV0Z0V3UHlMYkxDWkYwSFBJNUE?oc=5 |
| reddit | The 2028 United States presidential election (American Third Republic #10) (writeup in comments!) | https://www.reddit.com/r/u_giancarlo-w/comments/1apmb5m/the_2028_united_states_presidential_election/ |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0060`
- Confidence: `0.4500`
- Edge: `-0.0015`
- Reasoning: Matt Gaetz has some residual MAGA-aligned name recognition and may remain viable for Florida statewide office, but there is little evidence he is organizing for a serious 2028 presidential campaign. The 2028 GOP field is likely to be crowded with stronger national figures such as JD Vance, Ron DeSantis, Tucker Carlson, Byron Donalds, and possibly Steve Bannon. Ongoing legal and reputational controversies are a major obstacle. The market price of 0.75% is already very low and broadly reasonable, so the evidence does not justify a strong trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.006,
  "market_probability": 0.0075,
  "edge": -0.0015,
  "confidence": 0.45,
  "reasoning": "Matt Gaetz has some residual MAGA-aligned name recognition and may remain viable for Florida statewide office, but there is little evidence he is organizing for a serious 2028 presidential campaign. The 2028 GOP field is likely to be crowded with stronger national figures such as JD Vance, Ron DeSantis, Tucker Carlson, Byron Donalds, and possibly Steve Bannon. Ongoing legal and reputational controversies are a major obstacle. The market price of 0.75% is already very low and broadly reasonable, so the evidence does not justify a strong trade.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Matt Gaetz up 18 on James Uthmeier in GOP AG poll from Donald Trump pollster",
      "url": "https://news.google.com/rss/articles/CBMickFVX3lxTE44MGRQR1VCLWlOeGo0LUJsVFpfREJjT0I2U2lxcE9mdXhMUlEwUlA3MEJ6WVRrMGQ5RFpSSzFfbzJ4clpqSzZOYVY4WTBaWHpzLS12S1FXRi1iQzc0LWJqYkdVMmRzOWFvZklpbzVmR0IyQQ?oc=5",
      "summary": "A Florida GOP attorney general poll showing Gaetz ahead suggests he retains meaningful support among some Republican voters, at least in Florida."
    },
    {
      "source": "news",
      "title": "What’s next for Matt Gaetz: 5 possibilities",
      "url": "https://news.google.com/rss/articles/CBMie0FVX3lxTFBPeEV3TDUtN19Hei1RbHZqMC1hXzhSdlc4b3BVTURaLXdhdmtkX2tPQWtJTDV6d1BITUtjUFFCd0huSWdPT0Y3aEk3aU5Ta3JPMkJqYUhIaHdXZUdfZEdfSXNleTk3TGx6ODhsa0lJMnJWWG9JVWU2TUNVVdIBgAFBVV95cUxPekpaQnk1RzRXQ0VrWGJtR08zbUJxdWtjLWlaamhwTnREck0zZHRVVktDU3lVZklGaFZaTXV3ejBIWFQzVVRwN1pWR1JJYVNpam9KS0RHM0NESzdnTHNod3hWcnFucXl1aks4S1pHNzM3MmlaTkJJZTRTSWFxT293OQ?oc=5",
      "summary": "Coverage of Gaetz's future options keeps him in national political discussion, which is a prerequisite for any long-shot presidential path."
    },
    {
      "source": "news",
      "title": "In Florida primary, Matt Gaetz is fighting a battle over the...
```

## 90. Will Rand Paul win the 2028 Republican presidential nomination?

- Top market ID: `562000`
- Condition ID: `0xd10bc768ede58b53ed400594240b0a0603134a32dab89ec823a18759cbc180ca`
- YES/NO price: `0.0095` / `0.9905`
- Duration: `78944 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/30eaf4d6-baf5-4a69-a35c-113e4d74e911.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `562000`
- Selected condition: `0xd10bc768ede58b53ed400594240b0a0603134a32dab89ec823a18759cbc180ca`
- Selected question: Will Rand Paul win the 2028 Republican presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Rand Paul, 2028 Republican presidential nomination, 2028 GOP primary, Republican presidential nominee 2028, Rand Paul 2028`
- Queries:
  - Rand Paul 2028 Republican presidential nomination odds
  - 2028 GOP primary Rand Paul prediction market
  - Republican presidential nominee 2028 Rand Paul
  - Rand Paul 2028 presidential campaign news
  - 2028 Republican primary candidates odds

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Rand Paul 2028 Republican presidential nomination odds | 10 | 15 | news:ok(15), reddit:ok(0) |
| 2028 GOP primary Rand Paul prediction market | 10 | 15 | news:ok(15), reddit:ok(0) |
| Republican presidential nominee 2028 Rand Paul | 10 | 20 | news:ok(15), reddit:ok(6) |
| Rand Paul 2028 presidential campaign news | 10 | 17 | news:ok(15), reddit:ok(2) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Analysis \| Ranking the 2028 Republican presidential contenders - The Washington Post | https://news.google.com/rss/articles/CBMioAFBVV95cUxOS0lhbUg0cHNyLTg3YmphQy1aM0NqTFk0dk0xcHotSldqRGFzbjB6OHA1akZ1TG02MWQwSlVPNXJOX0tyNUlXWksybEsxVVNyNkI5eDQ0cFlSbXVoNHBiU0gxaTY1ejlMTDlRbWNtSFNGX3BfdEJpak1NbmhNZmhXZVJFaDhRblhWdkZTM0dERFlKcktnM05rNVZ0a1c1bGJ3?oc=5 |
| news | Rand Paul floats possible 2028 run, pushes back on Trump-era protectionism - Fox News | https://news.google.com/rss/articles/CBMipgFBVV95cUxPQWE5eHBxTE94ZmtnclRwR25nSjNHVWNTN0ozWDU0N3YwZms1cWdoU1RDNF9kR2lHOGVyU1FKbVNjTVNiSTk3WHVuLU5ZTW1fVmppRmFfYzNCVEp1ZWpVRkFJMkVvYlR2MFFacmZUMElzSFhsdjI0SkJaX0psMzRBVWNVVU12dndfZDVnYngxTEplVFVEVklJU0tpRnZHTEJ0Y0Z2R0FB0gGrAUFVX3lxTE9abmZuYXJxRnpsZ0RTanZtY2JscHVjdTdsTXdXSG1BN2tzNi0yQlc0Sm1ZQlc4X0tTYnR5ZXRKZzNKQnpfamVTWi1MM1N6SUZuYkxjbnAwaDM3aUxSMlU0UXNTM1JWRlo5NnpWRXVrSEpvN1V1N096aXdqYUtIUlp4YmJra2FiM3FxYUR4RWZjMHRHTTAzRm00Z0xtLWFNYkZIWHB2dGEtNGtYSQ?oc=5 |
| news | Sen. Rand Paul reveals whether he’d run for president in 2028 - New York Post | https://news.google.com/rss/articles/CBMilgFBVV95cUxOMXpaNHRmRFdEUmhmajFmbWJiOW9GNUZhXzlpSmNaMGJWYVV3M0pzMDI3WHJSZC1ueG1YMWRwN0lsOTI4dFp2X1Q2WEhrekdYX3pBU1VvYlFiby1aczhoWXRyX2I1ek56bTJoNjBVTGZBWDNDSFJEQlh0QnJ6RmpJWkFrR0N6ZGpjU01xWTNlVkgxdm9CY3c?oc=5 |
| news | 2028 Republican Nominee Odds for President - DeFi Rate | https://news.google.com/rss/articles/CBMigwFBVV95cUxNSWc4eWU4d3p5UDMyWUtNTlA0eUlIMktvQkJVaE9KaXhCMXZkU29yRzFKc0NhOUstUHhJdDc4aE9USlBLTGhNMUJjNlV5WXBXZWNxT25NTFpVbEZFa1Bydk5XU05hcnQ3ZzZ0Ri1lcW94Uld0VjRZS0F3UTM3WUhMSzRrSQ?oc=5 |
| news | My 2028 Predictions - Wake Up To Politics | https://news.google.com/rss/articles/CBMiZEFVX3lxTE5OVnRqQ1o4Q1lSblJOVGZtZWFCN2tyVWg0UU9oNW5nTU45RmtMS1NrMkJrTFlQbFJ2WjJYLXduVmVLYjI2VjBORk9RZVJzVGl2cDFWaFBiUVhkNEpPUGNjMnJQa20?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0120`
- Confidence: `0.3500`
- Edge: `0.0025`
- Reasoning: Rand Paul is openly considering a 2028 presidential run and has said the odds he runs are around '50-50,' which makes the market's sub-1% price plausibly a bit low. However, running is very different from winning the Republican nomination. Paul has a defined libertarian/non-interventionist constituency but has historically struggled to broaden that into a winning GOP primary coalition, and current early signals point strongly toward JD Vance as the dominant 2028 Republican frontrunner. The evidence supports some real chance that Paul enters the race, but little evidence that he could win it. The estimated edge over market is small and highly uncertain, so no trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.012,
  "market_probability": 0.0095,
  "edge": 0.0025,
  "confidence": 0.35,
  "reasoning": "Rand Paul is openly considering a 2028 presidential run and has said the odds he runs are around '50-50,' which makes the market's sub-1% price plausibly a bit low. However, running is very different from winning the Republican nomination. Paul has a defined libertarian/non-interventionist constituency but has historically struggled to broaden that into a winning GOP primary coalition, and current early signals point strongly toward JD Vance as the dominant 2028 Republican frontrunner. The evidence supports some real chance that Paul enters the race, but little evidence that he could win it. The estimated edge over market is small and highly uncertain, so no trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Rand Paul says he's '50-50' on running for president in 2028, 'thinking about it' - Fox News",
      "url": "https://news.google.com/rss/articles/CBMimwFBVV95cUxOQTlrWGdOM2ZVUkxIRXJGbEFpZ0tTeUhBNG8tUlJLbnplalhEMUhidG9LTFRhdGJ5TGVDcmc1RW5acVMxUmxYajFGUEtDZENNMF8tQThDUExqckZyZTlqNXBTdkI2STl6eE9oMURZbF9ReWxPM2FKWTVCZmxhdDhfc2pJRmt1eDFOaHNhVkJWX0ZVVmE2YUVNekpKONIBoAFBVV95cUxQMmZrS1NmZzFabGktYklWRDZrMHBfRlRfUnB6UmNSSlhCNGFxY1BybW1fZHV6ckRzTVBUU0t4cklrVnFlVUh6MGcxdjBpNDFjVDcxd05kejlIaDJJdEJhczFueE4tN3RsbWJLQzk4akJKZXVHWk9sel81Z2ZOMEV6blRKQi1kODd5OElTbkM1NXBkYmxlMTFCdkFjQ1BsTjg0?oc=5",
      "summary": "Paul publicly said he is considering a 2028 run and characterized his chances of running as roughly 50-50."
    },
    {
      "source": "news",
      "title": "Rand Paul Says 2028 Presidential Run Is ‘Fifty-Fifty’ - GV Wire",
      "url": "https://news.google.com/rss/articles/CBMiigFBVV95cUxPTi1hRTdSemZzVjBwWmJDX2NWNkxnYklHUlNCSzdKd0Fpbm1DSngwYUZwQ244WTYtTzhOMENRVTBONTB6aEp1LXN5bzRGTFlUZk9kRzItcDdoRlIwM1g0NmMtRHA1TEp4ODYwY2RKV1hGQUEtUzhlUm81WTBfcm1sbjNUN1pfWWZFblE?oc=5",
      "summary": "A...
```

## 91. Will Andy Beshear win the 2028 US Presidential Election?

- Top market ID: `561237`
- Condition ID: `0x09ad4955c170d46c6d80b5f554435b19e229ff7dbe55370892b64782336cc3b9`
- YES/NO price: `0.0105` / `0.9895`
- Duration: `79699 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/69e1ac98-a516-4298-b26e-61efc5228805.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561237`
- Selected condition: `0x09ad4955c170d46c6d80b5f554435b19e229ff7dbe55370892b64782336cc3b9`
- Selected question: Will Andy Beshear win the 2028 US Presidential Election?
- Matches top market: `true`

### Search Plan
- Keywords: `Andy Beshear, 2028 US Presidential Election, Democratic nomination 2028, US presidential election odds, Beshear 2028 campaign`
- Queries:
  - Andy Beshear 2028 presidential election odds
  - Andy Beshear 2028 campaign president
  - 2028 US Presidential Election prediction market Andy Beshear
  - Andy Beshear Democratic nomination 2028 odds
  - Will Andy Beshear win the 2028 US Presidential Election

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Andy Beshear 2028 presidential election odds | 10 | 18 | news:ok(15), reddit:ok(3) |
| Andy Beshear 2028 campaign president | 10 | 34 | news:ok(15), reddit:ok(20) |
| 2028 US Presidential Election prediction market Andy Beshear | 10 | 17 | news:ok(15), reddit:ok(2) |
| Andy Beshear Democratic nomination 2028 odds | 10 | 16 | news:ok(15), reddit:ok(1) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Andy Beshear - 2026 Election Polls & Odds - City & State New York | https://news.google.com/rss/articles/CBMifkFVX3lxTE94WVFTRkVJVWlUYlRDVzdjcEtXQWh3aTJPbER2VXprbHFNTm4zVC1SVjdnSl85ZmtDanJ0N0p3UzRyUHU1V1lnSEIwUm1vWmYzcjlJNmlfalVMUFRpRTVTczFsZUtOYk5EY2VBWDQ4cm9QWVc4ZEtnNVVFZ0xmQQ?oc=5 |
| news | Kentucky Gov. Andy Beshear Criticizes VP Vance: Latest Odds for Democratic Nominee in 2028 - Federal News Network | https://news.google.com/rss/articles/CBMizAFBVV95cUxNV1lMdHlESWNHLTJuV01DTFBEbURDVmUyRUxFWlI2cXFxeElacVhaNllRVFMxd05IcjhRY1pNLVQwalNRQl9ILUZoS2VMZ3FEWU5tN0FQZi1wTUNtVzlRdVc2aGtmNjJiNGNtWm1OUUN3WEZISVlwbm1fWGpJMzlGdjR6RGs0emd1SHQ0c3VCSDlfcms5dG5OMkdfUG1EaDRhTGpSWS1vd0ZJczZXSm1vN2ptVjRDSHlYdm9URl91ZGhnQkl4SWhHbHVVdmk?oc=5 |
| news | Newsom, Vance top picks in 2028 US presidential election betting odds - Asbury Park Press | https://news.google.com/rss/articles/CBMi0AFBVV95cUxNTlZiS25ZcWp4emZlM1lzRUJtRDFRNFcxNlJib3FnUWo5N2lURkctMldWVWJIYUZlZ3pibmdnbHp6aFNiSTctaG5BOFgtUVRGZDdKbW9uSmRDVGQxbHNvcV9LamZSeUlJX25MLXdJdjYzMlZrdXhseVZWU25WVktvdF9vLV9URHBWRUF2dWhhdmlGaXV5eU1KOGJrenZxM2NBR0xCV3lhNURqRjVUaW9FeU9TeXBBMnEweFlVWmpZd2hNUmNIaVVIdHVFN29WUTFk?oc=5 |
| news | 2028 Pennsylvania president Election \| Polls & Odds - PoliticsPA | https://news.google.com/rss/articles/CBMiY0FVX3lxTE1vYXQ3dlVZblZseGtSV0JmcVdzeWd0M1BudHZ3SW9wMk1aczF0a1Z6dzBLRWRXLXhfUkJhZ19CTndGd0xRZE40TlZBSVlzYkpGcGo5dy1zY2NYWUdqc1YxU2NBNA?oc=5 |
| news | Beshear gains ground with voters ahead of 2028 Democratic presidential primary, according to new poll - WHAS11 | https://news.google.com/rss/articles/CBMi5AFBVV95cUxOX0RKcUhkVC1MeHlJVUJWb1gyMkV5eFpZZlotLXc1TlJ1clB1ZEw1TnU1dGlJT1ROUXJmWXl4WE14djB1LTl0V2pCZ2d5bHczTk9rQlpUNHlLUndhMkZoaU1tMm9QNkdkcXBfME1aTHc4UVFySDk1a2QwNmJsSlVvdl9UOVhFTVVZZnc0UDkwUUJMVXZvSmk1YVZ3SlJBa1cwM3Y4cmRtNU9pWmV2c2t1cS16Ti13Z1dkUUlfM3JIbXZvakNyUlQzZHR5c1VPNnZOdlExbG04Q09TcXV2Y0pNcVFUMjI?oc=5 |

### LLM Decision
- Action: `BuyYes`
- Probability YES: `0.0220`
- Confidence: `0.3800`
- Edge: `0.0115`
- Reasoning: Andy Beshear appears to be a real but still long-shot 2028 contender. The evidence shows growing national activity, early-state travel, media attention, and some polling improvement among Democratic voters. However, he is not currently among the clear top-tier names in 2028 presidential betting markets, and winning requires both securing the Democratic nomination and then the general election. A rough path-based estimate puts him above the market's 1.05% price, but uncertainty is high because the race is very early.

LLM raw output excerpt:

```json
{
  "action": "buy_yes",
  "probability": 0.022,
  "market_probability": 0.0105,
  "edge": 0.0115,
  "confidence": 0.38,
  "reasoning": "Andy Beshear appears to be a real but still long-shot 2028 contender. The evidence shows growing national activity, early-state travel, media attention, and some polling improvement among Democratic voters. However, he is not currently among the clear top-tier names in 2028 presidential betting markets, and winning requires both securing the Democratic nomination and then the general election. A rough path-based estimate puts him above the market's 1.05% price, but uncertainty is high because the race is very early.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Beshear gains ground with voters ahead of 2028 Democratic presidential primary, according to new poll - WHAS11",
      "url": "https://news.google.com/rss/articles/CBMi5AFBVV95cUxOX0RKcUhkVC1MeHlJVUJWb1gyMkV5eFpZZlotLXc1TlJ1clB1ZEw1TnU1dGlJT1ROUXJmWXl4WE14djB1LTl0V2pCZ2d5bHczTk9rQlpUNHlLUndhMkZoaU1tMm9QNkdkcXBfME1aTHc4UVFySDk1a2QwNmJsSlVvdl9UOVhFTVVZZnc0UDkwUUJMVXZvSmk1YVZ3SlJBa1cwM3Y4cmRtNU9pWmV2c2t1cS16Ti13Z1dkUUlfM3JIbXZvakNyUlQzZHR5c1VPNnZOdlExbG04Q09TcXV2Y0pNcVFUMjI?oc=5",
      "summary": "Reports polling improvement for Beshear among Democratic primary voters, suggesting he is gaining some early national traction."
    },
    {
      "source": "news",
      "title": "Road to 2028: Beshear campaigns for Democrats in Iowa, Nevada, Ohio - Lexington Herald Leader",
      "url": "https://news.google.com/rss/articles/CBMie0FVX3lxTFA5NWJYXzduV2tzMmtfN0pubWNaeW8zSTlZS3lUaXgtRVlCWHA4YWhRaEpHaXRlR0xrRVNfT092TmQ5WFc3dDNwV2ZFeElMYlR3MHNidk9EeWNZQlF6OEFSbm5HNElMMWptQ2lONlR3dkJOdDQ3OC1mX19WVdIBe0FVX3lxTE9JYks2ZlkycUdTelltcHc0ZDdCejRFMzlEbHFsVF9jdzYyWEM1SFN2ZWlzWGtyM1NkcGRYRUlfaGV4c1pDNFhzZHVma1Q3SWJCNmJRSkl6VDMwVTlRMVdFSjBJQkFjQkV3Y1BaYVJzZFZDRWxqWU12MzRGWQ?oc=5",
      "summary": "Beshear is traveling to politically important states, including early or...
```

## 92. Will Ted Cruz win the 2028 Republican presidential nomination?

- Top market ID: `561989`
- Condition ID: `0x0ac23db1e56971022bc7e822b907a2466c618b34104ea72bc9fa95e41c86a9c6`
- YES/NO price: `0.0095` / `0.9905`
- Duration: `72037 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/8e3a56dc-22e2-406d-b735-1b77f115dc8e.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561989`
- Selected condition: `0x0ac23db1e56971022bc7e822b907a2466c618b34104ea72bc9fa95e41c86a9c6`
- Selected question: Will Ted Cruz win the 2028 Republican presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Ted Cruz, 2028 Republican presidential nomination, 2028 GOP nominee, Republican presidential primary 2028, Ted Cruz 2028 presidential campaign`
- Queries:
  - Ted Cruz 2028 Republican presidential nomination
  - Will Ted Cruz run for president in 2028
  - 2028 GOP presidential nominee Ted Cruz odds
  - Republican presidential primary 2028 candidates Ted Cruz
  - Ted Cruz 2028 presidential campaign news

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Ted Cruz 2028 Republican presidential nomination | 10 | 33 | news:ok(15), reddit:ok(19) |
| Will Ted Cruz run for president in 2028 | 10 | 33 | news:ok(15), reddit:ok(20) |
| 2028 GOP presidential nominee Ted Cruz odds | 10 | 15 | news:ok(15), reddit:ok(0) |
| Republican presidential primary 2028 candidates Ted Cruz | 10 | 30 | news:ok(15), reddit:ok(16) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| reddit | [EVENT] US Presidential Primaries, 2032 | https://www.reddit.com/r/GlobalPowers/comments/agdrau/event_us_presidential_primaries_2032/ |
| news | Republican senator says Ted Cruz wants to be president: What 2028 polls show - Newsweek | https://news.google.com/rss/articles/CBMipAFBVV95cUxQWjd3Wldxem5GMHZ6NmFrb0t4MkpqLUx5cDNUOF9UTEItZHQtajNDamVna2c1V2dMc2E5TW1aUTBxdlpWYkVLdXRTcTBDOVBocHd5VDVnSV9UbEt0MThoLVJraTU2WmNKNjNiN3llRkNONzU5YjF4aTFxSFZNckpSOUJXeEhsd090aVRTX3dfSDktUi14RVhyM0hQY0p2LWl5RTNhVg?oc=5 |
| news | JD Vance Heads to Iowa as VP While Ted Cruz Positions for 2028 Republican Race That Is Already Quietly Under Way - forei... | https://news.google.com/rss/articles/CBMi8wFBVV95cUxPNVBsUDNLbXl6NGp0M2hzZVE1SFRERWU3SXVONG9rSlA0M1QwTTlJSld3c01IYkRncG1fSzY2MzVxeGliZm5HMHU2SzdsX3ZlazUydjZIc2pUMGNPMFBnbUp5WVpLanZLVUdzRmI3YjJWdzZTRjdGbUdnN05qQW9TRFB2UEdUOXktdXc3M2hiNVBnVHZaek9EMFgwaFF0S2dXX0tRaUprakJ0a3l5bFp3S1BtT2ZQZ2lsQTl1dGlDM1JNc3VubVZLWTcySVMtczBkMzd1Rld2cERBTU01X3o2TFIzTTV4eHZUQ3VTMHRNWDZRU1E?oc=5 |
| news | Ted Cruz stokes 2028 speculation and Trumpworld blowback with Iran deal criticism - Washington Examiner | https://news.google.com/rss/articles/CBMimAFBVV95cUxOUzk5NUZrc1pYX3ExWGJqbUJncUJ4cXBwd2dkdU4weS1RdWhBVk9tdkwxX2hfb0ZFUVBpRjZWTTVGVTNMdHJxZU1DZ3lSNDZ4RFp5VDRueGdFQ2lsNEVIRFVqaThJNVJCcXVsekR5LUNQOHVZM3dWVkQyTnh1SjNST2htZnFZZjZCOTZaNmV0X2h3YnlZbi1SZA?oc=5 |
| news | Ted Cruz’s not-so-secret White House dreams have gotten JD Vance’s attention and annoyed Trump allies - CNN | https://news.google.com/rss/articles/CBMimwFBVV95cUxOa1VaODNKcDZfZUxpZFg5MGh1X21pTm1sMXo1bHhQSm1UVjU4ZVktMnI0R1F1eE5FT2ZqN0FLZlZ5MEx2MlpIUVRMTFI3V0FybUJjZnFUYnJfUUVRVXFsOUZLYUlLMEc1Sk1wbmlLcGhSc3FOY180VG9FNlJXZVhOM2cyZWY4T3lOMjdrZFQ0amdvSlhYVF9OQndBcw?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0180`
- Confidence: `0.3300`
- Edge: `0.0085`
- Reasoning: Ted Cruz appears to be positioning for a possible 2028 run, with Iowa activity and public comments drawing attention from JD Vance and Trump allies. His national name recognition and 2016 runner-up status give him a nonzero path. However, the current GOP field is likely to be dominated by Trump-aligned successors, especially JD Vance, and the evidence mainly supports that Cruz may run, not that he is likely to win. Reports of Trumpworld irritation and evangelical skepticism are meaningful negatives. My estimate is modestly above the market price, but the edge is small, highly uncertain, and far from resolution, so no_trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.018,
  "market_probability": 0.0095,
  "edge": 0.0085,
  "confidence": 0.33,
  "reasoning": "Ted Cruz appears to be positioning for a possible 2028 run, with Iowa activity and public comments drawing attention from JD Vance and Trump allies. His national name recognition and 2016 runner-up status give him a nonzero path. However, the current GOP field is likely to be dominated by Trump-aligned successors, especially JD Vance, and the evidence mainly supports that Cruz may run, not that he is likely to win. Reports of Trumpworld irritation and evangelical skepticism are meaningful negatives. My estimate is modestly above the market price, but the edge is small, highly uncertain, and far from resolution, so no_trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "JD Vance says Texas Sen. Ted Cruz is 'clearly' running for president",
      "url": "https://news.google.com/rss/articles/CBMi6wFBVV95cUxNYjZMRTdoTUh3MDRzYVYydDk2aGRLQWRCZ0JLTVlBV2Y2R3BBWDRyQzJ5UVRmaEFmX3lzdXBya1hMcEZSem5tUUt2bEtoSXhWQWs1QVNkaGJRdTc4bkwwTEh4c2Rob0JaV2xoZ0xRNFMxYkhkMTFHbjd5Z0xYUXNQZFg0WFl5VGpZSmFKSm1nRjdCUzBEWVhXdWtESkdZcGFSR2lMTEdpNUM1VFBnZ2ZTWFBtTnZpY1NncndhWFR3enBDc20tVHJCQTk2OWtqUnRyOENzS0M5bVNPYVkySW9FNDk0Nm1JdU44U0pZ?oc=5",
      "summary": "JD Vance publicly suggested Cruz is clearly preparing for a presidential run, indicating that Cruz is being treated as a real potential 2028 contender."
    },
    {
      "source": "news",
      "title": "Sen. Ted Cruz makes Iowa appearance, fueling speculation about another presidential bid",
      "url": "https://news.google.com/rss/articles/CBMiiwFBVV95cUxPMXNpUDN5Z28wSkZRSHpzTHdhUmhhWno2ZEc3T2dtemZrRVhZOVRHSS1iYVNDS3ZJQ0stM01CWDZhanFUcmVJUmVyZjJKeVlLVW0xYWY5SUhwd3ZkamtybVhCRUJxQVNRa2RnWnI3cXl5Vm4xOW1wQlNKWXhkRFhmMHBRbTZmSG1kTFEw?oc=5",
      "summary": "Cruz appearing in Iowa suggests early-state activity consistent with keeping a 2028 option open."
    },
    ...
```

## 93. Will Erika Kirk win the 2028 Republican presidential nomination?

- Top market ID: `562002`
- Condition ID: `0x7abed80b88301210ee83b7b14ec41bc9a5161e1af07254fbb26c6e2bf7182766`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `180003 ms`
- Audit path: `n/a`
- Error: `market probe exceeded timeout of 180 seconds`
- Flags: `workflow_timeout`

### Market Selection
- No market selected.

### Search Plan
- Keywords: ``
- Queries:

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|

### Evidence Sample
| Source | Title | URL |
|---|---|---|

### LLM Decision

## 94. Will Michelle Obama win the 2028 US Presidential Election?

- Top market ID: `561257`
- Condition ID: `0xbbbece074c2d4010e39e39c85ed67b1131180fcea616073c893fb6beaf51d783`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `86343 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/76c959fc-35aa-4bd2-8973-dfa758450def.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561257`
- Selected condition: `0xbbbece074c2d4010e39e39c85ed67b1131180fcea616073c893fb6beaf51d783`
- Selected question: Will Michelle Obama win the 2028 US Presidential Election?
- Matches top market: `true`

### Search Plan
- Keywords: `Michelle Obama, 2028 US Presidential Election, Democratic nominee 2028, US presidential election 2028, Michelle Obama 2028 campaign`
- Queries:
  - Michelle Obama 2028 presidential election odds
  - Will Michelle Obama run for president in 2028
  - 2028 US presidential election prediction market Michelle Obama
  - Michelle Obama Democratic nominee 2028 odds
  - 2028 presidential election candidates Michelle Obama

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Michelle Obama 2028 presidential election odds | 10 | 18 | news:ok(15), reddit:ok(3) |
| Will Michelle Obama run for president in 2028 | 10 | 32 | news:ok(15), reddit:ok(20) |
| 2028 US presidential election prediction market Michelle Obama | 10 | 15 | news:ok(15), reddit:ok(0) |
| Michelle Obama Democratic nominee 2028 odds | 10 | 17 | news:ok(15), reddit:ok(2) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Dana White for President? 2028 Presidential Election odds feat. Dwayne ‘The Rock’ Johnson, Michelle Obama, and more! - M... | https://news.google.com/rss/articles/CBMi2AFBVV95cUxOSnIxalF2aENkTkwyN1dCQV9zdkh6NF92SGpuaU1GbWlPMzNDMjA4QnRNTEpUSDJxOEcxWnRCS216cG1JRUlleVc4UzNqekt3OXBXWmY5Y29FZ3FVd2pMWGpsN1A4U2hYLWk4Sjd5SWs1YmczdHFTUk1xVVZLY0duN0s4TDlLRnlLYzBWRnpYZ0ZjSmxYaFF5RHRabUNDbVczbDlHTjlqWDhPMU9pcjdlQnJSSTdtMkF5YmhqVWF5QWpBUEJHRXc2U0QzM0pvUTJkcWl1ZDNOVHQ?oc=5 |
| reddit | Who's next up? | https://www.reddit.com/r/uspolitics/comments/1gni65c/whos_next_up/ |
| news | Who will follow Trump: Early 2028 Presidential odds on Michelle Obama, AOC, Vance, Kamala ... Donald Jr.? - NJ.com | https://news.google.com/rss/articles/CBMiyAFBVV95cUxNaVdlbTBNWFUxRVQ1dHh3a3JxSFZaLThCMWFyWTlJdDVQdWJpQUdjZjVJRXQ5MXhWTENtWDZtSWpacEIxQ19tRzlHbmxMVUpNWTB5WkxKUy1Ha1VDbGg4ZHAxelZHX043TmVUNGtLcFFXdDc4Z3BENEh2LXNhOXVyMkhrUy1mSHdORndBSm9laVJXNjdiV3Q2czZ2VmxVa0dUR2hCSkdCYmVIVS1YNFFrNlNhSDg1bDRtR1p2Q0cxQjhjTXUyZmVZVNIB3AFBVV95cUxPRW5pY3U0d05LMEdNRTd5R3hZWkM2WnNFU0oxdnRSaHBsRGRVbU5OMU5iQ245VUVlenljVzQ1R3dnaDZGMUdteldQc1JQdXNoRWN1RkNWUFZBdXl2eUxUV3hCTEVmSkdvR2pHQVdqb3pXLW1SQjJWUEJ6R0lNQWhUSHEtbThuMEs0UlZjVzFPcFpZOGN5NUZHdEFpWlpiX3VOR1BYN2wtQmE3cUtOamNGMVVyczhmU3Uya1YzRDY0dEtNb19xR2RQdHdIR28yX3pYYmVnNmZyWDNJbVlz?oc=5 |
| news | Vance, Newsom, AOC remain top picks in 2028 US presidential election betting odds - Asbury Park Press | https://news.google.com/rss/articles/CBMiywFBVV95cUxPRnhOaDVERjlKdXM2ekdYZjVJM0Y2ZVlEZVBRckVscUtqNWhZN0dvMFNMbk9ZOGFKUHZIUmhFSUJURWV2amhzT0ZwTUFFZWJCeVMzWVNpY295SmtXU2F3R0RpNnBwdURhbUJQcFpaa0NEM3oxNkRKeG9pVEdEYURJSmtQcE5EcWpNRm0xaFBkcEtsYm1QZ25sU0p0d3RzcHJ2LXFPenZlb3o4ZnZCcmhmOFlDcVVXRmhRUGYtWFBLVllTVWpkb0U5QjhxSQ?oc=5 |
| news | First President 2028 Odds Released—Michelle Obama vs JD Vance? - Newsweek | https://news.google.com/rss/articles/CBMiigFBVV95cUxOdE4wemswbVdvUHQ1dkpZN0NLazZFNHpHQzJsUkVzV2JrdWg4Zk1IY2hQSUEyUUxaX003akRhb00yeU1OaTJ6T2c3WjFHOElzN0ZqZE1xeXJyU1NObFFOYjUtZ3Y5VkVkQkluWm5vYW5ObTVCTXlKNnEyVVMwUkpGYi1qX3RCTEw0MVE?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0040`
- Confidence: `0.5500`
- Edge: `-0.0035`
- Reasoning: Michelle Obama has extremely high name recognition and periodically appears in early 2028 odds lists, but there is little concrete evidence she intends to run. The strongest available evidence points the other way: reports say she addressed the possibility and has historically shown no interest in elected office. To win the presidency she would first need to enter the race, win a crowded Democratic primary, and then win the general election. The market price of 0.75% is already very low, and while I estimate fair value slightly lower, the edge is small and evidence is weak this far out, so no trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.004,
  "market_probability": 0.0075,
  "edge": -0.0035,
  "confidence": 0.55,
  "reasoning": "Michelle Obama has extremely high name recognition and periodically appears in early 2028 odds lists, but there is little concrete evidence she intends to run. The strongest available evidence points the other way: reports say she addressed the possibility and has historically shown no interest in elected office. To win the presidency she would first need to enter the race, win a crowded Democratic primary, and then win the general election. The market price of 0.75% is already very low, and while I estimate fair value slightly lower, the edge is small and evidence is weak this far out, so no trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "First President 2028 Odds Released—Michelle Obama vs JD Vance?",
      "url": "https://news.google.com/rss/articles/CBMiigFBVV95cUxOdE4wemswbVdvUHQ1dkpZN0NLazZFNHpHQzJsUkVzV2JrdWg4Zk1IY2hQSUEyUUxaX003akRhb00yeU1OaTJ6T2c3WjFHOElzN0ZqZE1xeXJyU1NObFFOYjUtZ3Y5VkVkQkluWm5vYW5ObTVCTXlKNnEyVVMwUkpGYi1qX3RCTEw0MVE?oc=5",
      "summary": "Michelle Obama is prominent enough to be listed in early 2028 presidential odds, indicating some speculative market interest."
    },
    {
      "source": "news",
      "title": "Who will follow Trump: Early 2028 Presidential odds on Michelle Obama, AOC, Vance, Kamala ... Donald Jr.?",
      "url": "https://news.google.com/rss/articles/CBMiyAFBVV95cUxNaVdlbTBNWFUxRVQ1dHh3a3JxSFZaLThCMWFyWTlJdDVQdWJpQUdjZjVJRXQ5MXhWTENtWDZtSWpacEIxQ19tRzlHbmxMVUpNWTB5WkxKUy1Ha1VDbGg4ZHAxelZHX043TmVUNGtLcFFXdDc4Z3BENEh2LXNhOXVyMkhrUy1mSHdORndBSm9laVJXNjdiV3Q2czZ2VmxVa0dUR2hCSkdCYmVIVS1YNFFrNlNhSDg1bDRtR1p2Q0cxQjhjTXUyZmVZVNIB3AFBVV95cUxPRW5pY3U0d05LMEdNRTd5R3hZWkM2WnNFU0oxdnRSaHBsRGRVbU5OMU5iQ245VUVlenljVzQ1R3dnaDZGMUdteldQc1JQdXNoRWN1RkNWUFZBdXl2eUxUV3hCTEVmSkdvR2pHQVdqb3pXLW1SQjJWUEJ6R0lNQWhUSHEtbThuMEs0UlZjVzFPcFpZOGN5NUZHdEFpWlpiX3VOR1...
```

## 95. Will Eric Trump win the 2028 US Presidential Election?

- Top market ID: `561263`
- Condition ID: `0x2d3c4fc5cde6dfb43448402b912e41bd4453e3f030448ed026bff8f1a0bc072e`
- YES/NO price: `0.0065` / `0.9935`
- Duration: `81973 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/29c99f6c-9fef-4226-bc5d-f8d7d3253ac1.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561263`
- Selected condition: `0x2d3c4fc5cde6dfb43448402b912e41bd4453e3f030448ed026bff8f1a0bc072e`
- Selected question: Will Eric Trump win the 2028 US Presidential Election?
- Matches top market: `true`

### Search Plan
- Keywords: `Eric Trump, 2028 US Presidential Election, Republican nominee 2028, US president 2028, Trump family politics`
- Queries:
  - Eric Trump 2028 presidential election
  - Will Eric Trump run for president in 2028
  - Eric Trump Republican nominee 2028
  - 2028 US presidential election candidates Eric Trump
  - Eric Trump political plans 2028

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Eric Trump 2028 presidential election | 10 | 37 | news:ok(25), reddit:ok(12) |
| Will Eric Trump run for president in 2028 | 10 | 34 | news:ok(15), reddit:ok(20) |
| Eric Trump Republican nominee 2028 | 10 | 18 | news:ok(15), reddit:ok(3) |
| 2028 US presidential election candidates Eric Trump | 10 | 23 | news:ok(15), reddit:ok(8) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| reddit | If Eric Trump became governor of Florida, how would you react? | https://www.reddit.com/r/AskFlorida/comments/1jndsvu/if_eric_trump_became_governor_of_florida_how/ |
| news | California’s Newsom mulls 2028 US presidential run; Trump’s son Eric doesn’t rule one out - The Times of Israel | https://news.google.com/rss/articles/CBMikgFBVV95cUxPQVNMaEtET3ZpQ2l6ZDZSZWp0cjNxTlhLRVhYazFld3dRQ1VVMHEzM3o3Q3pwbkxlYXpCbEdaM18tS09tT0dHWndCbFR6RWlTQVBSTmhsV21KTFBMVEs5TmtDU011S3hRNTk0ZnF4Rm5zWnNpSXVoNzRFNzFRZ1RqUi11NmtwdWw3NXE3dVN0VUQ1Z9IBlwFBVV95cUxPZGxvUklfamIxMVBrRTg3dGlNMWtNTWhmekhHUzFLMlprWlBWTWdpcGI4NkhwYUZ2LW5JMFN2LUY4cTlwQXNSdG9UWGFjeEEzWjdjVEtRalNJMUNydDNZcllVT1dHaW1nb2RBYWRyX2Zxc2xmOHJkRkppbkFTRmRYdVRyTlpJNTU4M2psWTJCWXN4cHZPTlBJ?oc=5 |
| reddit | MMW: Trump is setting up multiple scenarios for USA to be in a war in 2028 so he can make a case that "Wartime powers" a... | https://www.reddit.com/r/MarkMyWords/comments/1jf189o/mmw_trump_is_setting_up_multiple_scenarios_for/ |
| news | Trump opens secret investigation into top Democrat after campaign cash spending spree on Super Bowl , luxury trips revea... | https://www.dailymail.com/news/article-15939623/Trump-opens-secret-investigation-Democrat-campaign-cash-spending-spree-Super-Bowl-luxury-trips-revealed.html |
| news | The 2028 US presidential election needs to be a landslide - The Hill | https://news.google.com/rss/articles/CBMiiAFBVV95cUxNYUQxaXVvNzFnUGhhM2lJd25MMXBHU0pGWThSU0tralZUbzJSdEdWRGx4T2poeXF0STYtN3gycWNYYXhSWW5fT0dLdkJ0Tk00bE1mMHpVNHdZTnVYOHBuNDVldkRacHlFQ0VtOS01Y25fdWhaMktHRzVoOUhrdm5idFl3ZlV6WXRm0gGOAUFVX3lxTFB0aTAzd1NXcFE5eTM2T0FZZElwbVRScFFHVGFSV2p2RVdPRW1lS25rZUY2anRBQ1Y3Q25vQTBLc21jTEdHMzgyaWhyNEt3UkxEdlpCdkdrN3NLOC1RTHl4Q3VYT21GWmZyYUZWUWNBX2dWWEhYY1FxWFJ1MGhSNlIwMjdhdVVaMldod3RzbWc?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0050`
- Confidence: `0.3500`
- Edge: `-0.0015`
- Reasoning: Eric Trump has received some media attention as a possible 2028 figure and has not ruled out a run, but the evidence is highly speculative. He is not currently a clear leading contender for the GOP nomination, and the path from teasing a run to winning both a major-party nomination and the general election is very narrow. The market price of 0.65% is broadly plausible for a long-shot dynastic candidate, with no strong edge either way.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.005,
  "market_probability": 0.0065,
  "edge": -0.0015,
  "confidence": 0.35,
  "reasoning": "Eric Trump has received some media attention as a possible 2028 figure and has not ruled out a run, but the evidence is highly speculative. He is not currently a clear leading contender for the GOP nomination, and the path from teasing a run to winning both a major-party nomination and the general election is very narrow. The market price of 0.65% is broadly plausible for a long-shot dynastic candidate, with no strong edge either way.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Eric Trump Keeps Teasing a Presidential Run",
      "url": "https://news.google.com/rss/articles/CBMibEFVX3lxTE9QVDY4SFVkdUtWWFZwdnNSRVNmN2lQTE9DNmdmVUUwYW1VNkM2UHlJcWJNRWp0RjBGenI2TDNZbGUzMEpUQ0UzY2ZQV1Uxb0labTRkeUdNQWxjUkJrR1lCMC1FNE02Z081UmMwSA?oc=5",
      "summary": "Reports that Eric Trump has been teasing the possibility of a presidential run, which supports a nonzero chance that he enters the 2028 race."
    },
    {
      "source": "news",
      "title": "California’s Newsom mulls 2028 US presidential run; Trump’s son Eric doesn’t rule one out",
      "url": "https://news.google.com/rss/articles/CBMikgFBVV95cUxPQVNMaEtET3ZpQ2l6ZDZSZWp0cjNxTlhLRVhYazFld3dRQ1VVMHEzM3o3Q3pwbkxlYXpCbEdaM18tS09tT0dHWndCbFR6RWlTQVBSTmhsV21KTFBMVEs5TmtDU011S3hRNTk0ZnF4Rm5zWnNpSXVoNzRFNzFRZ1RqUi11NmtwdWw3NXE3dVN0VUQ1Z9IBlwFBVV95cUxPZGxvUklfamIxMVBrRTg3dGlNMWtNTWhmekhHUzFLMlprWlBWTWdpcGI4NkhwYUZ2LW5JMFN2LUY4cTlwQXNSdG9UWGFjeEEzWjdjVEtRalNJMUNydDNZcllVT1dHaW1nb2RBYWRyX2Zxc2xmOHJkRkppbkFTRmRYdVRyTlpJNTU4M2psWTJCWXN4cHZPTlBJ?oc=5",
      "summary": "Eric Trump reportedly did not rule out a 2028 presidential run, keeping him in the speculative candidate pool."
    },
    {
      "source": "news",
      "title": "Chuck Todd Says He’d Bet on the 2028 GOP Nominee Being ‘Somebody With the Last Name of Trump’",
      "url": "https://news.google.com/rs...
```

## 96. Will Brian Kemp win the 2028 Republican presidential nomination?

- Top market ID: `561985`
- Condition ID: `0x42631e1a8c8e6389422b58b8e15b1b551892b9833651aa3bab25afab124354b5`
- YES/NO price: `0.0085` / `0.9915`
- Duration: `71342 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/0fec69e7-9dd5-4726-8373-f35a4961bda4.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561985`
- Selected condition: `0x42631e1a8c8e6389422b58b8e15b1b551892b9833651aa3bab25afab124354b5`
- Selected question: Will Brian Kemp win the 2028 Republican presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Brian Kemp, 2028 Republican presidential nomination, 2028 GOP primary, Republican nominee 2028, Brian Kemp presidential campaign`
- Queries:
  - Brian Kemp 2028 Republican presidential nomination
  - Brian Kemp 2028 GOP primary odds
  - Brian Kemp presidential campaign 2028
  - 2028 Republican nominee Brian Kemp
  - Brian Kemp running for president 2028

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Brian Kemp 2028 Republican presidential nomination | 10 | 18 | news:ok(15), reddit:ok(3) |
| Brian Kemp 2028 GOP primary odds | 10 | 23 | news:ok(22), reddit:ok(3) |
| Brian Kemp presidential campaign 2028 | 10 | 28 | news:ok(15), reddit:ok(15) |
| 2028 Republican nominee Brian Kemp | 10 | 34 | news:ok(25), reddit:ok(12) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| reddit | Does Jon Ossoff still stand a chance at winning the 2028 Democratic Presidential Nomination if he loses his 2026 Senate ... | https://www.reddit.com/r/imaginaryelections/comments/1k6aycw/does_jon_ossoff_still_stand_a_chance_at_winning/ |
| news | Analysis \| Ranking the 2028 Republican presidential contenders - The Washington Post | https://news.google.com/rss/articles/CBMioAFBVV95cUxOS0lhbUg0cHNyLTg3YmphQy1aM0NqTFk0dk0xcHotSldqRGFzbjB6OHA1akZ1TG02MWQwSlVPNXJOX0tyNUlXWksybEsxVVNyNkI5eDQ0cFlSbXVoNHBiU0gxaTY1ejlMTDlRbWNtSFNGX3BfdEJpak1NbmhNZmhXZVJFaDhRblhWdkZTM0dERFlKcktnM05rNVZ0a1c1bGJ3?oc=5 |
| news | Top 2028 Republican Presidential Candidates Revealed: Poll - Newsweek | https://news.google.com/rss/articles/CBMilgFBVV95cUxOVk0xVFpsZXZLOWVaVTUteXdQeUZ3SXhtc0NUc2REVnc1czZqUFVLR2dYN0xrVVc0Q0NwX2FGYktZZU1kYmx4WjRlNHhic3ViaHZ1YXBhVDA4VFNXRE8xRHdMWjBTMFl5aC1WcDJ1SUNlUVM5ZldIR3BkSDd0X0N6czVKdHJoN054VWpaTlVSMk1lQXhoNmc?oc=5 |
| news | Rick Jackson Could Be The GOP’s Presidential Nominee For 2028 - Cobb Courier | https://news.google.com/rss/articles/CBMioAFBVV95cUxQb1B6aG04di1zenNXLWFtYXJ1TDRLbVJXVW5RLS1WODJqRy1OOEwzRmJuX2ZfSnJiYjVlNzhYcU8yVDBISUlyY2YyYkNIUzZMcmw3YURnUTVfemRtVHZ4cS15SzdQb0xJd2F1SUs3R19DYmpSWlRNZEVDS0dIdUsyeWRaZmdQSGpmZk5COVFBejF4d3RTaldIaGJWVVhzcDhn?oc=5 |
| news | Marco Rubio would beat JD Vance by wide margin in 2028 presidential primaries, poll finds - The Jerusalem Post | https://news.google.com/rss/articles/CBMiZEFVX3lxTE1sSG9DODV3MHZMMlVEYUNyTEZWeGVoU2U1akw5U2xmNXk3bm5EVXdFT2N4SnpZTjNvWVVYcmdhdFhELTN6YU54ODBBZ2ZtOFB6Z3JXcmg4X2RzRXFmYWVpZTBBUko?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0150`
- Confidence: `0.3200`
- Edge: `0.0065`
- Reasoning: Brian Kemp is a plausible but still long-shot 2028 Republican contender. He is nationally known, term-limited as Georgia governor, and is being mentioned by political observers as a possible 2028 candidate. Passing on the 2026 Senate race may preserve a path toward a presidential run. However, the evidence does not show that he is actively building a presidential campaign, and early 2028 GOP attention appears more focused on figures such as JD Vance, Marco Rubio, Ted Cruz, and other nationally aligned Trump-era Republicans. The market price of 0.85% looks low relative to Kemp's plausible optionality, but the evidence is weak and the event is far away, so no_trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.015,
  "market_probability": 0.0085,
  "edge": 0.0065,
  "confidence": 0.32,
  "reasoning": "Brian Kemp is a plausible but still long-shot 2028 Republican contender. He is nationally known, term-limited as Georgia governor, and is being mentioned by political observers as a possible 2028 candidate. Passing on the 2026 Senate race may preserve a path toward a presidential run. However, the evidence does not show that he is actively building a presidential campaign, and early 2028 GOP attention appears more focused on figures such as JD Vance, Marco Rubio, Ted Cruz, and other nationally aligned Trump-era Republicans. The market price of 0.85% looks low relative to Kemp's plausible optionality, but the evidence is weak and the event is far away, so no_trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Christie on 2028 GOP nominee: Rubio, Vance and Kemp ‘come to mind really quickly’ - The Hill",
      "url": "https://news.google.com/rss/articles/CBMiiAFBVV95cUxOV3JvLVI0VTMzRHozN1JORFVrUFRIbFJYYk42bmQ5WVN3cVlMWlVWWFdGdkg1Ujlpby1LQTRLNEI0Z1g0NDBGZjB0bzBhcTI3RzVVV2RZOTFrcVZkdzNlN2JiUS1yaEdad1p2YkFzZWRTWWxzZzJPNUFab0dLY3FXVlhjVU83VkJi0gGOAUFVX3lxTE1MVlB0blZJb2M4RU1rbjFTSkdGYzlEUDNQRmpYOGFZMkdzaVdtSDlQVjZJLVJGcUYycFBmZHAxSXpoRXFLSWVSbmZPTUQyaHZwOVd2V3NDd3BTOVNCQVgzclZ4TE5heG40OE9IMWtvSVBVQThwYWpQcXN2U1U4VEZFTjd2eERWbWhnNkk1YUE?oc=5",
      "summary": "Chris Christie named Kemp alongside Rubio and Vance as someone who quickly comes to mind for the 2028 GOP nomination, indicating Kemp is taken seriously by some national Republican observers."
    },
    {
      "source": "news",
      "title": "Potential 2028 GOP contenders already making moves - Axios",
      "url": "https://news.google.com/rss/articles/CBMibkFVX3lxTE1ZUWR5Z242UjFCTGIyR0p3VGpFcTZRaGJRQzFiVFN2ZW5UdExUVExiLVVMdDgyTE9Da1drN1YwSW1HMnd6V1NlQ3BzMllwbDMtSkRZRkZnX3pELW90dUwzdl9XMmVWZWFTaVl5dzJB?oc=5",
      "summary": "Axios repo...
```

## 97. Will Gavin Newsom win the 2028 US Presidential Election?

- Top market ID: `561230`
- Condition ID: `0x4567b275e6b667a6217f5cb4f06a797d3a1eaf1d0281fb5bc8c75e2046ae7e57`
- YES/NO price: `0.1225` / `0.8775`
- Duration: `79439 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/d2628a8f-c74e-4eb2-a0f7-a1bb3f2eb62e.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561230`
- Selected condition: `0x4567b275e6b667a6217f5cb4f06a797d3a1eaf1d0281fb5bc8c75e2046ae7e57`
- Selected question: Will Gavin Newsom win the 2028 US Presidential Election?
- Matches top market: `true`

### Search Plan
- Keywords: `Gavin Newsom, 2028 US Presidential Election, Democratic nominee 2028, US president 2028, California governor`
- Queries:
  - Gavin Newsom 2028 presidential election prediction market
  - Will Gavin Newsom win the 2028 US Presidential Election
  - Gavin Newsom 2028 odds
  - 2028 US Presidential Election Gavin Newsom market
  - Democratic nominee 2028 Gavin Newsom odds

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Gavin Newsom 2028 presidential election prediction market | 10 | 15 | news:ok(15), reddit:ok(0) |
| Will Gavin Newsom win the 2028 US Presidential Election | 10 | 29 | news:ok(15), reddit:ok(20) |
| Gavin Newsom 2028 odds | 10 | 29 | news:ok(25), reddit:ok(5) |
| 2028 US Presidential Election Gavin Newsom market | 10 | 21 | news:ok(15), reddit:ok(6) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Presidential Election Winner 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMigwFBVV95cUxPZkxlbXBTTHNoQTNEOE9EVTJGTUtMbTEybmxKUldCLTlLQkg1SmFGZndjQXVGUFRGUzV0SzNydDdmSXBQS09XYXYxUjVSY0JxclBkYkVpTGlLS1N4UEloRlZ4QU1Pd2NLRlFSazl5SlE3MGlZVms3X1hyYUkzalNCX3pLQQ?oc=5 |
| news | AOC Presidential Chances After JD Vance Makes 2028 Prediction - Newsweek | https://news.google.com/rss/articles/CBMiiwFBVV95cUxNTmU4el9lbUpfYktmaHdpN1pfRVpOYll3TWplT0s1WF9kU0d1Ylh2a19NU1I0ck51N2NEc2UwdjRRamowZXBUbE5pOWxtaVdfLXFHdHZUZEloNFJmWm9vazA0WDJtTXg3OFBkZ2t0NXF4bmZMMWVpcEgyZUpUTDhZTGozLVhsRGVMdkJB?oc=5 |
| news | Democratic Presidential Nominee 2028 Odds & Prediction Market - CryptoSlate | https://news.google.com/rss/articles/CBMihwFBVV95cUxPVXZUY05wLURZX2dPUTVIMTBSZExiZm1KbW9Ma1kwUi1KTnliaDlFQlM1ODlFRlhfdWItNldRMHlsTl9UeDJmVWdRa0Z2eFZWR3BaX3YwNGNMdlh4azBSdTllbGh2SmwzMGozVlF5QnNrRU40a3huNHVzdXZ3MklHZlVNZ1JDLVk?oc=5 |
| news | Democratic Presidential Nominee Odds for 2028 - Federal News Network | https://news.google.com/rss/articles/CBMiiAFBVV95cUxPbUZ3RVgyVnY4eDhtVWZsUy1BU2QtTEE0U1FhZUFNaTBYOVpOSnN0LXpmYVFEODlXdF9lS2J0UWFmY1ZucWpveWJwSlhuNG1CZERsaVhYVUwwLWFrNlRHbzlZbGlsS19ya1J0eDJuVEhWalBEb0dxYi04NWpBYXVBekZWa25TU1dB?oc=5 |
| news | Who will win the 2028 presidential election? Prediction markets already have strong opinions - OregonLive.com | https://news.google.com/rss/articles/CBMi1wFBVV95cUxOVXhYbF81U2lNcGVzdDhGVUtsNUk0RmtLSXNuZ1NoeXpfekhwX0FMcF9wRHBrUEpZZkxWZDZ2bU5QTEhqRlBLV3dKaEIzVHB3bjJaeDNuY3B4cGR4R2pzRHZqc0RlVGNWYVA0YVc5MHpsWlZEcnEwOWVXYnRXRHc2R3JGaG1OcjB0TTQ5ZzdSMnNxZy11MGZJMnRiYlh5T1NOeUhqTDAzYkpoVG5VMFRnU0xzTkh6aXNpeEQxZV9zMUpjRjV3ZERIYm1BaUJ5TlJhQ09BUGlOSQ?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.1150`
- Confidence: `0.2500`
- Edge: `-0.0075`
- Reasoning: The 2028 election is still highly uncertain. Newsom is clearly viewed as a serious Democratic contender and receives substantial prediction-market and media attention, but he first has to win a crowded Democratic primary and then a general election. Available evidence suggests he is prominent but not dominant: Kamala Harris appears to lead him in some early Democratic polling, other candidates such as Rubio, AOC, Ossoff, and Harris are being priced or discussed, and a DOJ-related probe may create political risk. A fair estimate is close to the market price, with no strong edge.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.115,
  "market_probability": 0.1225,
  "edge": -0.0075,
  "confidence": 0.25,
  "reasoning": "The 2028 election is still highly uncertain. Newsom is clearly viewed as a serious Democratic contender and receives substantial prediction-market and media attention, but he first has to win a crowded Democratic primary and then a general election. Available evidence suggests he is prominent but not dominant: Kamala Harris appears to lead him in some early Democratic polling, other candidates such as Rubio, AOC, Ossoff, and Harris are being priced or discussed, and a DOJ-related probe may create political risk. A fair estimate is close to the market price, with no strong edge.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "What is Gavin Newsom doing?",
      "url": "https://news.google.com/rss/articles/CBMiZkFVX3lxTE1rNVJBM3B1TmQ4aGhLUEthN3NLSG9KVEQzRUxOSDNNSjdWQ2lvX0VjZk43WElxNUZfZWlXMnB5WHA4UjVQZFh0UlpualJjWXpZemFRbGVIWTlkQWZjTXFLQkRiM0dDQQ?oc=5",
      "summary": "Silver Bulletin coverage indicates Newsom is actively positioning himself in ways consistent with a possible 2028 presidential run."
    },
    {
      "source": "news",
      "title": "Gavin Newsom’s Presidential Chances Amid DOJ Probe",
      "url": "https://news.google.com/rss/articles/CBMiiwFBVV95cUxPclBGRjVBd3J2LVR3eDFUQjNGXzNtczlmVmZzSXFubmJfZmxLemZ1SXBVeW1HMGU4WnNYbV9NSV85X3MwSDJNdHV5VVZ5MEpJWndtQldjTVhlc0VyOFhaM2VMYkI5TzZpdDY1X3R4VldaOHVlUUxteWpPbldqTU90VkNUazc2Rkt3SVVR?oc=5",
      "summary": "Newsweek frames Newsom as having meaningful presidential chances, reinforcing that he is one of the main early Democratic prospects."
    },
    {
      "source": "news",
      "title": "2028 Democratic Presidential Primary: Latest Polls",
      "url": "https://news.google.com/rss/articles/CBMijwFBVV95cUxPSUg2TUVZbERhNXlwUVNleEdVNkg5Q1ZLeGlCdzFtREVyYk5LNTF1b3QyNmFkZ1hRVGttMWM0SGczeXFLRU5OMWFNZHU2eXNtdml4NzRza2Vtd1Q4YWw0aUlvOWdOdTJoalhyWmpPN...
```

## 98. Will Berhanu Nega be the next Prime Minister of Ethiopia?

- Top market ID: `2063130`
- Condition ID: `0x72af7d77091bd2209f78a45a13876beefc734768177dbc0c8171f515ba1a52a7`
- YES/NO price: `0.0120` / `0.9880`
- Duration: `52395 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/6d1c6792-0ee1-42aa-b77c-a82323dde78c.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `2063130`
- Selected condition: `0x72af7d77091bd2209f78a45a13876beefc734768177dbc0c8171f515ba1a52a7`
- Selected question: Will Berhanu Nega be the next Prime Minister of Ethiopia?
- Matches top market: `true`

### Search Plan
- Keywords: `Berhanu Nega, Prime Minister of Ethiopia, Ethiopia next prime minister, Ethiopian politics, Abiy Ahmed successor, Ethiopian government leadership`
- Queries:
  - Berhanu Nega next Prime Minister of Ethiopia
  - Will Berhanu Nega become Ethiopia prime minister
  - Ethiopia next prime minister Berhanu Nega
  - Berhanu Nega Ethiopian politics leadership
  - Abiy Ahmed successor Berhanu Nega

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Berhanu Nega next Prime Minister of Ethiopia | 10 | 17 | news:ok(15), reddit:ok(2) |
| Will Berhanu Nega become Ethiopia prime minister | 10 | 17 | news:ok(15), reddit:ok(2) |
| Ethiopia next prime minister Berhanu Nega | 10 | 17 | news:ok(15), reddit:ok(2) |
| Berhanu Nega Ethiopian politics leadership | 10 | 15 | news:ok(15), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | From rebel to reformer: Berhanu Nega steps down ahead of Ethiopia’s vote - The Africa Report | https://news.google.com/rss/articles/CBMirwFBVV95cUxNWUJKckVIRExIR0xGMEQ0ekczVDhnNXdoNU1ZUDMxQmpfNVp3RHg3TTdqRklERWI1cUluc09Pc3BJMzBxNFVzcUVvc3BJMUpwTFNTUGJVSTFrckJUV2ZHdmRXVDdTQnU4aGZFZ05oZFQyMlNyQkZkYTlYMGVGUFZvbDlHclNWNHVMbl96TEdmRHZQTGs3bDRaMUJwLTBiNXNtdmdab2Y5bUtIZkdiNTdr?oc=5 |
| news | Can Berhanu Nega’s liberalism democratize Ethiopia’s elite discourse? - Ethiopia Insight | https://news.google.com/rss/articles/CBMisAFBVV95cUxNVnJua0Z5WDZfcUJYeEF5UWhNbk9BZ3ZSV0NubWh5QTd0NWdtSm5fV3NOMDFBT1dJeGtYbUw5ckh2bF9JUHU4SVFOMzdYRjNSZWZnbmpMbjQ0YWM5Sjl6OTJwNHlFb0ppeUVLVXF1STdvVGZUZ2x6UHRkZnRNZTVwMG5Nd2NlUjVKU0VzSmZuU3RVLU9zWXQtWUh1ZEpUcTdQcVZxQTZETFF4ZjJwNUg3UtIBtgFBVV95cUxOQ3duZHNjYkpPNk9Qa3Y3R1JUai1CR2FLbXdpOGwtYlJ6YUE2R3VucWsxZlVNZE5RSy1YSjd0ejRoQjRhb3FwYUliQjNFNzdHZTk4Nm55UDN4NUotZnZVMFBXNnRkc3dyblE1cUNFdllYVG1paHAxY1owYkRnWDV6OXVjZUk1bW9sb0ljODlGU3dxVF9MTkpuSXBGYTdEMzJ6RmV4aXJaLXhfOXJ5Ri0xZ3prUEJydw?oc=5 |
| news | Ethiopia Drops Charges Against ESAT, OMN, Berhanu Nega and Jawar Mohammed - Tadias Magazine | https://news.google.com/rss/articles/CBMiqAFBVV95cUxPaTFMRDEwTlV2SnpiUHg0SXA1WVVjUS1ETm9qZHJCTnNVRWU0V0lVOC12djQ3SUNmdVBLYUNqTnRoeXphaVFKNVZkN2pnUXBaS1YzNk9Ea3RfbXpEUUpCOEtSdHhkZW93QXhVclZBTXRxempCTnRmUHdOSW1kbmY0dTM2bEdqdk1rVi1GX0FpUHlUY3FPRmFNZVNzSGpGbFJrWW5GOEtjSjk?oc=5 |
| news | Ethiopia opposition leader Berhanu Nega leads new party - The Africa Report | https://news.google.com/rss/articles/CBMimgFBVV95cUxPZVNXR0VDaFFhYTIxUmdSeWpkT05adnhBSjREdHRzOXdnTzV1Q0pEeFMzem5lR2RGdmxvQVk3X3lIbk1ob2h1S0J0N2x6dDVScGl0NEVpMlpVc3VfZzhUNlRwSDV1eF9uTUpwYmNRckZuZ2lUQzgxSDZ1cVU5UlNHb0dmRE9VSEpVVGMzM1AxRVhLaEFTeF9vdnFB?oc=5 |
| news | Gensler: AI is the most transformative technology of our time - StartupHub.ai | https://news.google.com/rss/articles/CBMiwAFBVV95cUxPUndieXlXdU9xR2lDa2h3NjVlUkZTT0NqYmJFNDdWbm9IRF8xUTZielczZzRyNHR3NFEwYWlKb2lTN3VjODJUbmtnN0FjbjZuRlE5VFFTaUJfSnJOWlZPbWRoME9aLUw2d2JCVVJRSzUySXh1cGs2ZlEyNHc0Vm1mZFA5cUZBY3ZhUnNXYmk4SElET1JsOTlhYkVlQ0xVWHRpSkd3c09MUkpVNl9uM2dpU296alVNVnN1VVhIVEdvQS0?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0060`
- Confidence: `0.5500`
- Edge: `-0.0045`
- Reasoning: Berhanu Nega is a nationally known Ethiopian opposition figure and has at times been close enough to formal politics to be relevant, but the evidence does not show a realistic path for him to become Ethiopia's next prime minister. Abiy Ahmed and the Prosperity Party remain the dominant governing force, while Berhanu has stepped down from leadership of Ezema and appears more like a marginal or technocratic political figure than a likely successor. The market price is already very low, and the available evidence is mostly stale or indirect, so the negative edge is not strong enough to justify an aggressive trade.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.006,
  "market_probability": 0.0105,
  "edge": -0.0045,
  "confidence": 0.55,
  "reasoning": "Berhanu Nega is a nationally known Ethiopian opposition figure and has at times been close enough to formal politics to be relevant, but the evidence does not show a realistic path for him to become Ethiopia's next prime minister. Abiy Ahmed and the Prosperity Party remain the dominant governing force, while Berhanu has stepped down from leadership of Ezema and appears more like a marginal or technocratic political figure than a likely successor. The market price is already very low, and the available evidence is mostly stale or indirect, so the negative edge is not strong enough to justify an aggressive trade.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Ethiopia opposition leader Berhanu Nega leads new party",
      "url": "https://news.google.com/rss/articles/CBMimgFBVV95cUxPZVNXR0VDaFFhYTIxUmdSeWpkT05adnhBSjREdHRzOXdnTzV1Q0pEeFMzem5lR2RGdmxvQVk3X3lIbk1ob2h1S0J0N2x6dDVScGl0NEVpMlpVc3VfZzhUNlRwSDV1eF9uTUpwYmNRckZuZ2lUQzgxSDZ1cVU5UlNHb0dmRE9VSEpVVGMzM1AxRVhLaEFTeF9vdnFB?oc=5",
      "summary": "Berhanu has led a recognized opposition party, indicating some national political relevance."
    },
    {
      "source": "news",
      "title": "Exiled Opposition Leader Berhanu Nega Returns to Ethiopia",
      "url": "https://news.google.com/rss/articles/CBMilgFBVV95cUxOVkVKQUUxTHdDU09pMXdrUHk3UnRUcjY5eWl1X0VPUnV5c3pLZjJMVEFqT0MxeWxhSXNBTkw5Uml6MjJ3c0lWZ3RwWjN0QkliZS14UVV4cDhiOXkxWnhuNUJFN0ZISVpBS3NlQkdRYmdSWGJxTndVcHVBalBYb1pHMXlRY0xrdEl2U256WVdmUGNKSjUxT2c?oc=5",
      "summary": "His return from exile after political opening under Abiy restored him as a visible opposition figure."
    },
    {
      "source": "news",
      "title": "Abiy Ahmed’s power base is more fragile than ever",
      "url": "https://news.google.com/rss/articles/CBMimAFBVV95cUxOczNyZXJnc0NjNFNCcXRwT0s2dDVKU0JCUWZncTkzR2FPZG5NR3VuU0...
```

## 99. Will Wes Moore win the 2028 Democratic presidential nomination?

- Top market ID: `559656`
- Condition ID: `0x61d9486c0f7e14ed98f3b177b6adcb3cd45646c92e8bbfbf209789b86472d4b6`
- YES/NO price: `0.0145` / `0.9855`
- Duration: `83141 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/9ab5483e-eed5-45a1-ae40-05222763c2d4.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559656`
- Selected condition: `0x61d9486c0f7e14ed98f3b177b6adcb3cd45646c92e8bbfbf209789b86472d4b6`
- Selected question: Will Wes Moore win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Wes Moore, 2028 Democratic presidential nomination, Democratic Party 2028, 2028 U.S. presidential election, Democratic presidential primary`
- Queries:
  - Wes Moore 2028 Democratic presidential nomination
  - Wes Moore 2028 presidential campaign
  - 2028 Democratic presidential primary candidates Wes Moore
  - Wes Moore potential 2028 Democrat nominee
  - 2028 Democratic nomination odds Wes Moore

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Wes Moore 2028 Democratic presidential nomination | 10 | 30 | news:ok(15), reddit:ok(15) |
| Wes Moore 2028 presidential campaign | 10 | 34 | news:ok(15), reddit:ok(20) |
| 2028 Democratic presidential primary candidates Wes Moore | 10 | 30 | news:ok(15), reddit:ok(15) |
| Wes Moore potential 2028 Democrat nominee | 10 | 19 | news:ok(15), reddit:ok(4) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| reddit | Wes Moore is the Democratic Party ‘s best candidate in 2028 | https://www.reddit.com/r/YAPms/comments/1gsbedh/wes_moore_is_the_democratic_party_s_best/ |
| reddit | A loon’s observations: Wes Moore is the Democrats best candidate in 2028. | https://www.reddit.com/r/AngryObservation/comments/1gsbdjy/a_loons_observations_wes_moore_is_the_democrats/ |
| news | Maryland Gov. Wes Moore starts down path to re-election as 2028 looms in the future - NBC News | https://news.google.com/rss/articles/CBMisAFBVV95cUxNMkRtVnZ3MDNtOFN0OWZTUkpyRHR1UmtfOHlveTFPTFB4NWhCRlVxMEg0cTJBbTJZajdpUml5TVd2V1JQcktMbWxPQThmc2d5RFNPbC1OeU9iLWlEU0VMRGxFbW5NOHc2N1BDN2g0czV1TGtISHJaSi1MZWlyOE9YQU5xMmxmSGtycmlEUWlZWDQ2cVIzOThKdWtDcThwR0prRFN4M0dIcWVuV0t2RjRhdA?oc=5 |
| news | New Poll Shows How Top 2028 Potential Democratic Candidates Have Shifted - Newsweek | https://news.google.com/rss/articles/CBMiqgFBVV95cUxORVE3S3Nxd0JZdHpSSGlXUjZvVXhqLXRyX0VYNXMySEtYVG5iZjVWczROMnNGYTg3a2wtZnBkU1RsNUg5Zlo3ODQxUVh6VFh0SEgwQmJZUVpSUnl3TTZvSVd1QmJtNTQ2bmxkVnZOMVJfLUhWa0FmWTVjQ0J2eHhBbHdEYUdleWliSmJvVkNvSVA2S3dsQ0p3Uzd5SWtxMG9iVmNjb1FsRzFzZw?oc=5 |
| news | 2028 Democratic Presidential Nominee Odds & Prediction Markets - Covers.com | https://news.google.com/rss/articles/CBMijwFBVV95cUxQU1huWWQwTnJrdzRPQW9USGF4SEpiN0t1VHlMU1AteHVUU085bHZrelFRNXNacFJnVUpvakI3TXJDTGwxTUZxbUtrWUxsRFNJYkV4cEJsZ3ZUSGE1VDJpM2NoLWVheW5FZHRsanJtX1JrV3g2SFNHajV6MDF5OHNtb3M4ZFJfSzBTbTdzVHY1bw?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0300`
- Confidence: `0.3500`
- Edge: `0.0155`
- Reasoning: Wes Moore appears to be taking plausible early steps toward a 2028 run and is being treated by major outlets as a potential Democratic contender. At 1.45%, the market may be somewhat low for a sitting governor with national-profile potential. However, the evidence is still mostly speculative, the field is likely to be very crowded, Moore has limited national polling strength, and early polling appears to favor better-known figures such as Kamala Harris. Because the apparent edge is based on weak early-cycle signals rather than hard commitments or strong polling, no trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.03,
  "market_probability": 0.0145,
  "edge": 0.0155,
  "confidence": 0.35,
  "reasoning": "Wes Moore appears to be taking plausible early steps toward a 2028 run and is being treated by major outlets as a potential Democratic contender. At 1.45%, the market may be somewhat low for a sitting governor with national-profile potential. However, the evidence is still mostly speculative, the field is likely to be very crowded, Moore has limited national polling strength, and early polling appears to favor better-known figures such as Kamala Harris. Because the apparent edge is based on weak early-cycle signals rather than hard commitments or strong polling, no trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Wes Moore to give commencement addresses in 2028 battleground states",
      "url": "https://news.google.com/rss/articles/CBMikAFBVV95cUxPV0h2QUp4ajJVbUo5ajBZZGVSdGd0N3ZTXzZxRUlKZUVhaG9IUHBiR0ZKNUtDVzY5djNTMDhublpkUlh2TnlEMGF3OG8wZDg0Z29LdEg3TVJ3bjUtNi1WajF3cEhDRFdaeUVoSUZBZGxXMGVCb2F4ZVRyaGpiUUhobTNjTFlQNWJjZ2IwYXJ1UTbSAZYBQVVfeXFMUDZJdVJfdGFCWU53REp4bFJRS09oMGtGYjVkSmJ3dHU0QVpLSjI5bVQyS3JJcFVaV1pMTDkzSlVtSnlqc0dlOEwzOFBzWU9WMUJVZy05N2tkdDlYMnlqeG5YajZhb2pKTFA0WjVlRzVtUjZBQ2ljMnJYY3E2TGMtdS1JM2Q0QzBfQ05yaVRiMVI3NFJQdUlR?oc=5",
      "summary": "Moore is making appearances in states relevant to a 2028 presidential campaign, suggesting national positioning."
    },
    {
      "source": "news",
      "title": "Here are the Democrats taking early steps in potential 2028 White House bids",
      "url": "https://news.google.com/rss/articles/CBMitAFBVV95cUxPdDlnQXBmdkNlRGZRZEtqLUZYQjV1VnR4ZUI3cWx1c01NYXV2ZFNaU3ZIa3JnMmdCYzRiWEFFUDNsOHdJaTQ5SHU5c0F4elhBMnBvUlVQejhxSURyZjV4eUlqVkNrcXVlSnR3X0FmbkxLQW9tV3l1WFV3RXJWdGtvRVA0NDBYWnBraWxrUHRqT25vUF9QZVdkQ3ZHOFljSUxzQmNZMkRfTXBPd1NYRTVtOUpMRjc?oc=5",
      "summary": "Reuters lists Moore among Democrats taking early steps toward a possible 2...
```

## 100. Will Chris Murphy win the 2028 Democratic presidential nomination?

- Top market ID: `559691`
- Condition ID: `0xc720fcfa9e29346a976902f87e0f0f3bdc31d43af501b4fdef4f1780a30dd359`
- YES/NO price: `0.0085` / `0.9915`
- Duration: `82908 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/3e886fc3-0f41-4445-91e9-94a7a6ed8fb0.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `559691`
- Selected condition: `0xc720fcfa9e29346a976902f87e0f0f3bdc31d43af501b4fdef4f1780a30dd359`
- Selected question: Will Chris Murphy win the 2028 Democratic presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Chris Murphy, 2028 Democratic presidential nomination, Democratic primaries 2028, 2028 U.S. presidential election, Democratic nominee`
- Queries:
  - Chris Murphy 2028 Democratic presidential nomination
  - Will Chris Murphy run for president in 2028
  - 2028 Democratic primary Chris Murphy odds
  - Democratic presidential candidates 2028 Chris Murphy
  - Chris Murphy 2028 presidential campaign

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Chris Murphy 2028 Democratic presidential nomination | 10 | 21 | news:ok(15), reddit:ok(12) |
| Will Chris Murphy run for president in 2028 | 10 | 26 | news:ok(15), reddit:ok(20) |
| 2028 Democratic primary Chris Murphy odds | 10 | 16 | news:ok(15), reddit:ok(1) |
| Democratic presidential candidates 2028 Chris Murphy | 10 | 22 | news:ok(15), reddit:ok(14) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Analysis \| Who’s leading the wide-open 2028 Democratic presidential field? - The Washington Post | https://news.google.com/rss/articles/CBMirgFBVV95cUxPZHpVMTIyNE84czNfOXFfUkZfMjNaTTlnNzVoU1NCejBvSG1wekpKREZ2QXZSbXVBNlZINHVHMVF3S0ZsVlZSYk1FVkdLTEk2RS1MdTNTRjA1MzhqSUt1cFRHUXhER3B6MmtJcTE5QkVUWmJrYTRGMHBlcHFXQ1JsQlA3NzE4TFRia3dtcF9QNmxpV2xFcm52NWdjdmlaZkkwTHIxTVZLNXZvNl9tLVE?oc=5 |
| news | 2028 presidential preview? 2 possible Democratic candidates in NH this week - NBC Boston | https://news.google.com/rss/articles/CBMiwwFBVV95cUxNMFZHQzVWdXR0NDdRMmxZUG03S0VwRDhPM3Y3R0RNU2g0M3owdVdzTHR1eEd3UU1ZS0xfdmdHNU5YSXFyeHJrYlhiWURRQV9MMlVmV2ZuM3Rtb0VzXzRVQmV4dmNrMzdPV05ERmdCV1hVNXhNZVp0QnI5RzBVWEd0UkEyUWpMNjBpc1ZsZmlLTEp3d3dlZzBSbEpIaWhfaUt3SGFsQjg4QjAwOGJVaUNWZHEtMnh5dWJ3VlZXbW9PSUdSRFnSAcsBQVVfeXFMTUdmbk1US2pYX1J1Nlg1SzloOUNCenpYM1JsdEtxak1zUlQzRVhvUFEtY1d3ZjdtWFo0T1pWYTI5b2EzUHJERm5ndWhXYzdnRTNPZ0JrY2FYbUtpeGFzb043NlZ6RHY1VVdTX1RydDdsNlBLR1R2MUpMeDVxQXdvanZ2TnNUa0dzYU0yUGw0djMzWE1GbzBwYTk0Vmx0S09QUjhTQmpEX0kzLU5va0ozUGxDX09EdFpIX2lZQ21rQUZmQlZYZWpCa2NaemM?oc=5 |
| news | The 2028 Democratic presidential contender must-have accessory: a tell-all book - Washington Examiner | https://news.google.com/rss/articles/CBMivgFBVV95cUxQbzVQYlJUbFNSczN1dkczX0psUjcwYlJ2NUhnSDk2SlVrT1kyQ1oxemtNbTlEcEtlUFJMLVJRUzlTdVlHV1ZBTFJqMEZnVG5yNU4ybVlUWHJ4UzJ3Mm5zWXpQRXFjclVkNWFqNHRha21nek5Kdy1sdTNPUUdoZEhjeW9ZV182LXRoeGVOOGxicFdRMHJEbHp0TUdPb1JXU2MwVVJLX3AyN0RzdXZCYW1ISzFaWEU5bFZJLVczOEFR?oc=5 |
| reddit | CentennialElections' 2028 Democratic Candidate Tier List (As of May 2025) | https://www.reddit.com/r/thespinroom/comments/1kice8q/centennialelections_2028_democratic_candidate/ |
| reddit | A New Era: 2028 Presidential Primaries | https://www.reddit.com/r/Presidentialpoll/comments/15pa2xs/a_new_era_2028_presidential_primaries/ |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0110`
- Confidence: `0.3200`
- Edge: `0.0025`
- Reasoning: Chris Murphy is plausibly positioning himself for 2028 through media appearances, a new book, sharper anti-Trump/anti-GOP messaging, and inclusion in early contender lists. However, he remains a low-name-recognition senator from a safe blue state with no clear national base, and early 2028 coverage/polling is dominated by higher-profile figures such as Gavin Newsom, Pete Buttigieg, Josh Shapiro, Kamala Harris, and others. The market price of 0.85% is low but not obviously wrong; a fair estimate is around 1.1%, implying only a small edge with weak evidence, so no trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.011,
  "market_probability": 0.0085,
  "edge": 0.0025,
  "confidence": 0.32,
  "reasoning": "Chris Murphy is plausibly positioning himself for 2028 through media appearances, a new book, sharper anti-Trump/anti-GOP messaging, and inclusion in early contender lists. However, he remains a low-name-recognition senator from a safe blue state with no clear national base, and early 2028 coverage/polling is dominated by higher-profile figures such as Gavin Newsom, Pete Buttigieg, Josh Shapiro, Kamala Harris, and others. The market price of 0.85% is low but not obviously wrong; a fair estimate is around 1.1%, implying only a small edge with weak evidence, so no trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Political journalist John Fund reacts to Democrat Senator Chris Murphy’s answer when he was asked whether he would run for president in 2028",
      "url": "https://news.google.com/rss/articles/CBMi4AFBVV95cUxQZWVjcGs5S3R4TEE0c2gxOHJtanF4V255WmFYWTE4MXlpQ29YbTRKZDNiWXFtekc2SFI5RUlqWEU2YnQ5dVREak1jbXc1eUJ5UzI4QmZhSVMtUFhLOUh2REdsRGt0dTlTY0xfV1lLV2UtVVZscUJyaE1BN0hqbzJUTWNvbDJaWFVMSDhGajlNVVlrS3kxN09OQVh2S3lpWU1NbFBqRzJCN25tdjhsOGlnWmh1b1pHbnBMOFJNLTI1VU1YWVhtYUdZNDhVMTNqOTZJX1AwSWxLbmNVQ1cyUzQ1Qg?oc=5",
      "summary": "Murphy is being asked directly about a possible 2028 presidential run, indicating he is at least part of the speculative field."
    },
    {
      "source": "news",
      "title": "Chris Murphy wants to fight",
      "url": "https://news.google.com/rss/articles/CBMiYEFVX3lxTE9UWUtnTGZxMFlGSzdLNUhRMmhDdkNjZi1maW5YN0VSX3RvV2drbzQydm9WMWxCeV9BSGIzNVJIbUtJd0M1cXFoS0s4SXNGSEZ4LXRRQkRLaDV3ZkVrNWEyYg?oc=5",
      "summary": "Coverage frames Murphy as adopting a more combative political posture, which could be consistent with building a national profile ahead of 2028."
    },
    {
      "source": "news",
      "title": "Chris Murphy releases new book to rebuild America’...
```
