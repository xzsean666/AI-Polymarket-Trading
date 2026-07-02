# Polymarket Top Market Audit

- Generated at: 2026-07-02 08:33:46.826187378 UTC
- Config: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../configs/production.example.toml`
- LLM: `openai` / `gpt-5.5`
- Search sources: `news, reddit`
- Limit: `100`
- Top market fetch limit: `100`
- Concurrency: `1`
- Per-market timeout seconds: `420`
- Problem markets: `0`

## Summary

| # | Top Market | YES | NO | Match | AI P(YES) | Gap | Action | Conf | Risk | Evidence | Flags |
|---:|---|---:|---:|---|---:|---:|---|---:|---|---:|---|
| 29 | Will Byron Donalds win the 2028 Republican presidential nomination? | 0.0075 | 0.9925 | yes | 0.0060 | -0.0015 | NoTrade | 0.42 | decision_not_executable | 5 | low_confidence |
| 93 | Will Erika Kirk win the 2028 Republican presidential nomination? | 0.0075 | 0.9925 | yes | 0.0030 | -0.0045 | NoTrade | 0.55 | decision_not_executable | 5 | low_confidence |

## 29. Will Byron Donalds win the 2028 Republican presidential nomination?

- Top market ID: `561986`
- Condition ID: `0xd1747284d6048b2a3dcfbee489db405f36de18f9590197dd0e5c9f0c246bf050`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `74342 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/bb6e5cc3-23b3-45cf-85a6-29e0512251c6.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `561986`
- Selected condition: `0xd1747284d6048b2a3dcfbee489db405f36de18f9590197dd0e5c9f0c246bf050`
- Selected question: Will Byron Donalds win the 2028 Republican presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Byron Donalds, 2028 Republican presidential nomination, 2028 GOP primary, Republican nominee 2028, US presidential election 2028`
- Queries:
  - Byron Donalds 2028 Republican presidential nomination
  - Byron Donalds 2028 GOP primary odds
  - 2028 Republican presidential nominee prediction market
  - Byron Donalds presidential campaign 2028
  - Republican nominee 2028 Byron Donalds

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Byron Donalds 2028 Republican presidential nomination | 10 | 17 | news:ok(15), reddit:ok(2) |
| Byron Donalds 2028 GOP primary odds | 10 | 15 | news:ok(15), reddit:ok(0) |
| 2028 Republican presidential nominee prediction market | 10 | 17 | news:ok(15), reddit:ok(2) |
| Byron Donalds presidential campaign 2028 | 10 | 19 | news:ok(15), reddit:ok(5) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Rep. Byron Donalds picks: Marco Rubio or JD Vance for 2028? - The Washington Post | https://news.google.com/rss/articles/CBMi8wFBVV95cUxPZlVMRmhyRmNhbU1EVS1jbklSaXVfTWJLS2RJRUhRR0x0Q1Y0LUdWamh2am5UMTE0VlNTa3VZeE5KQUlHV2JBVjdwMlVYZFFfUmg1QmlVaGwxQlBjZXNTbDk5R0h1VzBtUXhWalE0UUp4cEFEdXpqdG03dmJzdnlEYUtwOFVRRnFEcjFNR2xNbHVoN3hCM3k5SVRPaFItRlRXTWg1YnVLcC1BTTlXVU9rMGk1aUNITGJYeVBCbGw0cFFMcUNKT0tBbHExMUcwcTZqcFR0eHQ4bElFM1hOUEZwTnVZRGVjT3pPUjQzNUoyRENpWjA?oc=5 |
| news | Asked again about running for President, Byron Donalds says he has no interest in return to D.C. - Florida Politics | https://news.google.com/rss/articles/CBMifEFVX3lxTE03d24wRThXOUVrVGJMTnFXbkJuNk1Xc2dlMEZWZWlIWjlLYlNGclJuQlpZZ3lZMVpqZi1EcU40UUZHN1RvR3NwZlA4a014WVJXNE8xbUZuMW5ZaUV1cnlmLXZGOHJEVmc2NzVwUGlrWUhiUmREaWpJNk1FWWU?oc=5 |
| news | Byron Donalds for President? ‘Timing’ is everything - The Miami Times | https://news.google.com/rss/articles/CBMi3AFBVV95cUxPX2JZb19nZ3FJc1hyNTUwR0NHamgzVTQ3QVFGZW14Rk0zOGo2ZWo3c2Rqa3ZJV20xT2lDYmFqVnE1aFZWcmNNUU1DdXNETU4xRkNSVDdXbGZLU2szUjJqMzJITE5DSUV4SFpsTURTSGV3Q1drYURzYm1faHRoMXlYWHFRQ2VUNGxQVDh6NHNnQlJicUN6bDA2NGhVM1hwc2xzVm53bjJZSzNwaDg0RUZlekoxLUY3TFdMalNFcHRkZDFPNHctaDcwMllHN2Y4UTl1TEpKWXdDZTVyRUdT0gHiAUFVX3lxTE56RDBNVm4wWTZrRTVEMVVCcnIwUlhtZ1VjM2F2N3BhM3Bfd2dNWGVRdnRmd2gzb1UwUGs5bk9IeENxaEdyMG04T0piTzJZRzhOME52RGFRa0xEdVl5cjBZZXN5V2d6azZLQkJHVkFUNHJjcXRYRkl2eDVfbjlfRWVTa25qbEdNSm9SVFJ6UWRNOUNFWVNUVjUtaWtGY28yNzVyd2ZMVnFVUWF5TDBLT09NNlB3TXBvQk9aMHFSYk1NQ2VNRjk4TVFlY2NENXhWc1lZNkp2bDZwak9XXzRhRHE0M0E?oc=5 |
| news | Byron Donalds for President? ‘Timing’ is everything - Florida Politics | https://news.google.com/rss/articles/CBMigAFBVV95cUxQdEVhb3hHTVp5TWJWS0t2bXo3alZxbnJSak1fUTF4dHVqTU5JVDlsckZhZWNJNUZCZHpnVHFtV3FPMlZxYjZqNU50MUk5WURaNVUzeEY5bVptVExDR1BrazRsdXhLR3ZDTG4xTHlnVHlNTTVZQVF4Rzh5OEtaekVqbg?oc=5 |
| news | 2028 Republican VP nominee - Coinbase | https://news.google.com/rss/articles/CBMicEFVX3lxTE9yVkdZSUxlV29nRHlyLUxUMnUzaW11X2pfSWlydWZIanBXcmtyaFhqRWtxb3o1OU45S3lwUGRFZ0Z6aFZQeFI2ajREQWRXS2JkUjF5clgyN3dQYTFLcXBEeWJzN0phTi1kdC1IZE1hT0M?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0060`
- Confidence: `0.4200`
- Edge: `-0.0015`
- Reasoning: Byron Donalds has some upside as a Trump-aligned Florida Republican and could become more nationally relevant if he wins higher office, but the evidence does not show a serious 2028 presidential campaign forming. Most 2028 GOP nomination coverage and markets focus on JD Vance, Marco Rubio, Ron DeSantis, and other better-known figures. Donalds-related articles appear mostly speculative, and one favorable poll headline likely concerns a current Florida GOP primary rather than the 2028 presidential nomination. The market price of 0.75% is already very low and broadly reasonable, leaving no clear actionable edge.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.006,
  "market_probability": 0.0075,
  "edge": -0.0015,
  "confidence": 0.42,
  "reasoning": "Byron Donalds has some upside as a Trump-aligned Florida Republican and could become more nationally relevant if he wins higher office, but the evidence does not show a serious 2028 presidential campaign forming. Most 2028 GOP nomination coverage and markets focus on JD Vance, Marco Rubio, Ron DeSantis, and other better-known figures. Donalds-related articles appear mostly speculative, and one favorable poll headline likely concerns a current Florida GOP primary rather than the 2028 presidential nomination. The market price of 0.75% is already very low and broadly reasonable, leaving no clear actionable edge.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "Byron Donalds for President? ‘Timing’ is everything",
      "url": "https://news.google.com/rss/articles/CBMi3AFBVV95cUxPX2JZb19nZ3FJc1hyNTUwR0NHamgzVTQ3QVFGZW14Rk0zOGo2ZWo3c2Rqa3ZJV20xT2lDYmFqVnE1aFZWcmNNUU1DdXNETU4xRkNSVDdXbGZLU2szUjJqMzJITE5DSUV4SFpsTURTSGV3Q1drYURzYm1faHRoMXlYWHFRQ2VUNGxQVDh6NHNnQlJicUN6bDA2NGhVM1hwc2xzVm53bjJZSzNwaDg0RUZlekoxLUY3TFdMalNFcHRkZDFPNHctaDcwMllHN2Y4UTl1TEpKWXdDZTVyRUdT0gHiAUFVX3lxTE56RDBNVm4wWTZrRTVEMVVCcnIwUlhtZ1VjM2F2N3BhM3Bfd2dNWGVRdnRmd2gzb1UwUGs5bk9IeENxaEdyMG04T0piTzJZRzhOME52RGFRa0xEdVl5cjBZZXN5V2d6azZLQkJHVkFUNHJjcXRYRkl2eDVfbjlfRWVTa25qbEdNSm9SVFJ6UWRNOUNFWVNUVjUtaWtGY28yNzVyd2ZMVnFVUWF5TDBLT09NNlB3TXBvQk9aMHFSYk1NQ2VNRjk4TVFlY2NENXhWc1lZNkp2bDZwak9XXzRhRHE0M0E?oc=5",
      "summary": "Speculative coverage suggests Donalds is at least being discussed as a future presidential possibility, though not necessarily for 2028."
    },
    {
      "source": "news",
      "title": "Poll: Byron Donalds leads current GOP primary by 30+ points, despite many Republicans being open to other options",
      "url": "https://news.google.com/rss/articles/CBMimAJBVV95cUxNYjdSZVZQWnBjbGJNbHFWWGVnZWVjVjZ4WE5OSHBlNXJQVzJxMVhpQjJFb...
```

## 93. Will Erika Kirk win the 2028 Republican presidential nomination?

- Top market ID: `562002`
- Condition ID: `0x7abed80b88301210ee83b7b14ec41bc9a5161e1af07254fbb26c6e2bf7182766`
- YES/NO price: `0.0075` / `0.9925`
- Duration: `85599 ms`
- Audit path: `/home/sean/Astrid/trading/AI-Polymarket-Trading/crates/app-orchestrator/../../data/top-market-audit/audit/b2179fe8-9f07-47e3-aa86-ec3d66d6112f.json`
- Flags: `low_confidence`

### Market Selection
- Selected ID: `562002`
- Selected condition: `0x7abed80b88301210ee83b7b14ec41bc9a5161e1af07254fbb26c6e2bf7182766`
- Selected question: Will Erika Kirk win the 2028 Republican presidential nomination?
- Matches top market: `true`

### Search Plan
- Keywords: `Erika Kirk, 2028 Republican presidential nomination, Republican Party nominee 2028, 2028 GOP primary, U.S. presidential election 2028`
- Queries:
  - Erika Kirk 2028 Republican presidential nomination
  - Erika Kirk GOP primary 2028
  - 2028 Republican presidential nominee Erika Kirk
  - Erika Kirk presidential campaign 2028
  - Republican Party 2028 presidential candidates Erika Kirk

### Search Responses
| Query | Returned | Total | Source Statuses |
|---|---:|---:|---|
| Erika Kirk 2028 Republican presidential nomination | 10 | 15 | news:ok(15), reddit:ok(0) |
| Erika Kirk GOP primary 2028 | 10 | 15 | news:ok(15), reddit:ok(0) |
| 2028 Republican presidential nominee Erika Kirk | 10 | 15 | news:ok(15), reddit:ok(0) |
| Erika Kirk presidential campaign 2028 | 10 | 25 | news:ok(25), reddit:ok(0) |

### Evidence Sample
| Source | Title | URL |
|---|---|---|
| news | Turning Point USA's Erika Kirk backs Vice President JD Vance's potential 2028 presidential bid - AP News | https://news.google.com/rss/articles/CBMiqwFBVV95cUxOWlNocUFibmpJMVZSdW42Q3B0dGFJMUVncHh2RFpJQW1HRXhSWDZJUjk3ZkxRLXFKUWF6bU1SRVU2cnREMXFnNDVodE5scGFPeXNlYnNmcG01YzVlbFBhYU81X3Q0ZFc3WlU4RnNYQ0cteUVvWVNVVnJqZE5SWmx2eEJINkx0TG9TczliRkIzaHlGQkpxNWFlV2ZCQWJqYjFxREdHYkc4Q3FRa3M?oc=5 |
| news | Erika Kirk, the widow of Charlie Kirk, endorsed Vice President JD Vance for the 2028 presidential election, promising to... | https://news.google.com/rss/articles/CBMi0wFBVV95cUxNaUdXbzBodldjRndKX3VkQ3I3UU15VTNwWHdBNEEyQ0ttQlNUS1RocHNfbERPWTdhQ3JNUElDTjJMaVItZ0FmQlNvLUQtN2JCUVB2N3pfM1NxaG5GUExaSzlNYXlBd3llczFfTi1FclA2SVh3ZFNmU240TUV4djNrZzJfdS1DQnZxbzlYdXlnS1dSdU1BR1hFeTVBUkJNSzNlTDBTbWhXQVpuLVpIT3lCOU1rU1VPRnBvRnh0WnlkYXgzaUZEWXdTZjR3NE5jcnpFMkFJ?oc=5 |
| news | Erika Kirk says Turning Point will throw weight behind JD Vance for 2028 presidential campaign - Yahoo News Canada | https://news.google.com/rss/articles/CBMiekFVX3lxTE9HcE1yYmxvdm9kdlAzQVlJQXQ4TTFhNXB4aHg3SHhNcGpPXzdpVkZTM20tbHdPdVlKUmM2dDA0X2NFbzRzUEZ0azJORktIb2JCdy03bmlDbmJxT2xWVi16RHB1MDJta0FRcXpIeXZkU3ZRajZCYnREaFlB?oc=5 |
| news | MAGA figures clash over who replaces Trump in 2028 as Erika Kirk endorses JD Vance - TRT World | https://news.google.com/rss/articles/CBMiWEFVX3lxTE8xOUZ0RTQwcF9XODNSdkdVLVdWQVMyVHdMZmpEMzZaZ245MTdPMXJoUGM1cUVWMjNYN2tLTnFIYjBYQWo1Sk1tQ1BKbzF6ODIzRF83ZzFqQXk?oc=5 |
| news | Erika Kirk Endorses JD Vance for 2028 - The New York Times | https://news.google.com/rss/articles/CBMingFBVV95cUxOeVo0V2FIXzRRR3BtSzd2emF5QWpiNGhlRjRTaDFPeXdtSnBHazZtVlBXZlRZbnBkUnpHZTc2cnoxVVExRGhsUE5IZWU3Ti1uTjRpaDBObGtZaFZhRGg0bnNJdksyYW52VVBOazF4RnZyTF9TMFl1a3pnc1B0M2o3WW55VVQ3dHI0WHJlUnNab0RfNG5ucEtlMnlVVGhtQQ?oc=5 |

### LLM Decision
- Action: `NoTrade`
- Probability YES: `0.0030`
- Confidence: `0.5500`
- Edge: `-0.0045`
- Reasoning: The evidence overwhelmingly points away from Erika Kirk seeking or winning the 2028 Republican nomination. Multiple mainstream sources report that she endorsed JD Vance and that Turning Point USA support for Vance is being organized, which is inconsistent with her own nomination bid. Vance appears to be the early MAGA/front-runner figure, while Erika Kirk is mentioned mainly in rumor/speculation pieces about a possible soft launch. Given the very long time horizon and the possibility of unusual political shocks, the probability is not zero, but it appears below the already-low market price. Edge is small in absolute terms, so no_trade is preferred.

LLM raw output excerpt:

```json
{
  "action": "no_trade",
  "probability": 0.003,
  "market_probability": 0.0075,
  "edge": -0.0045,
  "confidence": 0.55,
  "reasoning": "The evidence overwhelmingly points away from Erika Kirk seeking or winning the 2028 Republican nomination. Multiple mainstream sources report that she endorsed JD Vance and that Turning Point USA support for Vance is being organized, which is inconsistent with her own nomination bid. Vance appears to be the early MAGA/front-runner figure, while Erika Kirk is mentioned mainly in rumor/speculation pieces about a possible soft launch. Given the very long time horizon and the possibility of unusual political shocks, the probability is not zero, but it appears below the already-low market price. Edge is small in absolute terms, so no_trade is preferred.",
  "supporting_evidence": [
    {
      "source": "news",
      "title": "People Think Erika Kirk Just Soft-Launched a 2028 Presidential Campaign & There Are Many Thoughts",
      "url": "https://news.google.com/rss/articles/CBMidkFVX3lxTFA3aTk0dDlxZFpMRGFGdUtwbEVQakF0LUU5QTF6X0dmQXRSaVRCb1U0XzUtajY5TDhUVlctMWVrd2VSeWx4djVGWlZxcjVITXBWTXZuSW5hOXpYS3hiTWhacjl1Z0t1TFdmMlRJNEpOU2tPZEFDSXc?oc=5",
      "summary": "Some observers interpreted a TPUSA event speech as hinting at a possible future political campaign, but this appears speculative rather than evidence of an actual 2028 run."
    },
    {
      "source": "news",
      "title": "Erika Kirk running for president in 2028? Rumors surface after TPUSA event speech, ‘This is a soft launch’",
      "url": "https://news.google.com/rss/articles/CBMigwJBVV95cUxOcWY1NWd6WDQ5cGhuOVVKSzJhMFl6UTdCSVY2QUpYVWNCXzZvbzA5d3J5U2pkaDdrbzdaX0pqbTQ0TUR3bVN0OFV1cUlEUzFJY1AxUUxSd0VXbVhJX2l1NENFSzZnR08zTU9McG1oWmRPS1pQNkpBUlVBRG1CWUJXTGJNMDRvNzEwSWZqTV9PUVU4UmIyZGttc0xkczBsc3JkUUhOOVB5eFZwdWZpYWdYVFBKcThZX09SaG5Eblh3NGdyd3g4Wnk2ck5lcHVtcF9SUDBqOWNRajBIMktiS19yUTJJV1dvV0Y2M0hrRTJBaHlEY2ZreDJUS1dpWWxTYzlLOUEw0gGIAkFVX3lxTFBxYnVoNXZ1RzJIdUNiM0dPVkxEeUJQVWJuOH...
```
