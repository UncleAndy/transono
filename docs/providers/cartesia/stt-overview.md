---
agent:
  instructions: Use this search API to find relevant content across this site with keywords or natural-language queries, instead of crawling individual pages. Results are returned in Markdown.
  endpoint: https://docs.cartesia.ai/.well-known/search?q={query}
  method: GET
  documentation: https://developers.cloudflare.com/ai-search/how-to/search-for-agents/
---

> ## Documentation Index
> Fetch the complete documentation index at: https://docs.cartesia.ai/llms.txt
> Use this file to discover all available pages before exploring further.

# Ink 2

Ink 2 is our fastest, most accurate multilingual streaming speech-to-text model — the lowest word error rate and best turn detection of any streaming STT model, specifically built for production voice agents. It transcribes structured data like phone numbers, dates, and emails right the first time, and knows when a speaker starts and finishes from the semantics of the conversation.

Turn detection is built in, so you don't need a separate voice activity detector (VAD). Ink 2 sends turn events (`turn.start`, `turn.update`, `turn.eager_end`, `turn.resume`, and `turn.end`), so your agent knows exactly when to listen and when to respond. See [Turn detection](https://docs.cartesia.ai/use-the-api/stt/turns.md) for how the events work, or [Compare STT endpoints](https://docs.cartesia.ai/use-the-api/stt/compare-endpoints.md) to run Ink 2 with or without turn detection.

| Model | Release Date | Languages | Status |
| - | - | - | - |
| `ink-2` | October 13, 2026 | `en`, `fr`, `hi`, `ja`, `es` | Stable |
| `ink-preview` | November 17, 2026 | [44 languages](https://docs.cartesia.ai/use-the-api/stt/languages.md) | Preview |

`ink-preview` runs our newest multilingual model. It supports 44 languages, returns [word timestamps](https://docs.cartesia.ai/use-the-api/stt/word-timestamps.md) and [detected languages](https://docs.cartesia.ai/use-the-api/stt/languages.md#detected-languages), takes [language hints](https://docs.cartesia.ai/use-the-api/stt/languages.md#language-hints), and lets you [adjust keyterms and hints mid-stream](https://docs.cartesia.ai/use-the-api/stt/keyterms.md#change-keyterms-mid-stream). It can change without notice, so use `ink-2` for production traffic that needs stable behavior.

For information on `ink-whisper`, see our page on [Older STT Models](https://docs.cartesia.ai/build-with-cartesia/stt/older-models.md).

## `ink-preview` - November 2026

New Features:

* **More languages.** [Supports 44 languages](https://docs.cartesia.ai/use-the-api/stt/languages.md). Add [language hints](https://docs.cartesia.ai/use-the-api/stt/languages.md#language-hints) to steer transcription toward the languages you expect.
* **Language detection.** Returns a list of languages detected and their confidence scores.
* **Word timestamps.** Returns a [start and end time](https://docs.cartesia.ai/use-the-api/stt/word-timestamps.md) for every word.
* **More keyterms.** Up to 500 keyterms totaling 5,000 characters, and you can change them mid-stream.

Both `ink-2` and `ink-preview` can end a turn with an empty `transcript`. Skip these turns instead of replying. See [Turn detection](https://docs.cartesia.ai/use-the-api/stt/turns.md).

## Where to go next

> [card] [Try it out online](https://www.cartesia.ai/ink)
>
> No sign-up or code required

> [card] [Start building](https://docs.cartesia.ai/build-with-cartesia/stt/guides)
>
> Guides and best practices
