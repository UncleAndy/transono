# Источники документации провайдеров

Все страницы получены 2026-12-24. Официальные сайты иногда возвращают HTML
даже для `.md`-адресов — такие файлы сохранены как есть или сконвертированы в
Markdown (указано ниже). Для проверки актуальности сверяйтесь с указанными URL.

## OpenAI

- https://developers.openai.com/api/docs/guides/realtime.md — `openai/realtime.md`
- https://developers.openai.com/api/docs/guides/voice-websockets.md — `openai/voice-websockets.md` (GPT-Live и Realtime WebSocket)
- https://developers.openai.com/api/docs/guides/realtime-translation.md — `openai/realtime-translation.md`
- https://developers.openai.com/api/docs/guides/realtime-conversations.md — `openai/realtime-conversations.md`
- https://developers.openai.com/api/reference/resources/realtime/server-events.md — `openai/realtime-server-events.md`
- https://developers.openai.com/api/reference/resources/realtime/client-events.md — `openai/realtime-client-events.md`

## Google Gemini

- https://aistudio.google.com/docs/live-api.md — `google-gemini/live-api.md`
- https://aistudio.google.com/docs/live-api/live-translate.md — `google-gemini/live-translate.md`
- https://aistudio.google.com/docs/live-api/get-started-websocket.md — `google-gemini/get-started-websocket.md`
- https://aistudio.google.com/docs/live-api/live-interactions.md — `google-gemini/live-interactions.md`
- https://ai.google.dev/api/live.md — `google-gemini/api-bidi-generate-content.md`
- https://aistudio.google.com/docs/models/gemini-4-live-translate.md — `google-gemini/model-live-translate.md`

## Azure

- https://learn.microsoft.com/en-us/azure/ai-services/speech-service/speech-translation — `azure/speech-translation.md` (HTML → Markdown)
- https://learn.microsoft.com/en-us/azure/ai-services/speech-service/how-to-translate-speech — `azure/how-to-translate-speech.md` (HTML → Markdown)
- https://learn.microsoft.com/en-us/azure/ai-services/speech-service/how-to-use-live-interpreter — `azure/how-to-use-live-interpreter.md` (HTML → Markdown)
- https://learn.microsoft.com/en-us/azure/ai-services/speech-service/voice-live — `azure/voice-live.md`, raw `.html`
- https://learn.microsoft.com/en-us/azure/ai-services/speech-service/voice-live-how-to — `azure/voice-live-how-to.md`, raw `.html`
- https://learn.microsoft.com/en-us/azure/ai-realtime-api/overview — `azure/openai-realtime-overview.md` (при запросе отдан шаблон/страница без содержимого)

## AWS Nova Sonic

- https://docs.aws.amazon.com/nova/latest/userguide/speech-bidirection.md — `aws-nova/speech-bidirection.md`
- https://docs.aws.amazon.com/nova/latest/userguide/speech.md — `aws-nova/speech.md`
- https://docs.aws.amazon.com/nova/latest/userguide/s2s-example.md — `aws-nova/s2s-example.md`
- https://docs.aws.amazon.com/nova/latest/nova2-userguide/sonic-getting-started.md — `aws-nova/nova2-sonic-getting-started.md`
- https://docs.aws.amazon.com/bedrock/latest/APIReference/API_runtime_InvokeModelWithBidirectionalStream.md — `aws-nova/invoke-model-bidirectional.md`

## Soniox

- https://docs.soniox.com/translation.mdx — `soniox/translation.mdx`
- https://docs.soniox.com/translation/get-started.mdx — `soniox/translation-get-started.mdx`
- https://docs.soniox.com/translation/stt-translation/rt-translation.mdx — `soniox/rt-translation.mdx`
- https://docs.soniox.com/stt/rt/real-time-transcription.mdx — `soniox/rt-stt.mdx`
- https://docs.soniox.com/tts/rt/real-time-generation.mdx — `soniox/rt-tts.mdx`
- https://docs.soniox.com/omnio.mdx — `soniox/omnio.mdx`
- https://docs.soniox.com/omnio/connecting.mdx — `soniox/omnio-connecting.mdx`
- https://docs.soniox.com/api-reference/stt/websocket-api.mdx — `soniox/ws-stt.mdx`
- https://docs.soniox.com/api-reference/tts/websocket-api.mdx — `soniox/ws-tts.mdx`
- https://docs.soniox.com/api-reference/interactions/websocket-api.mdx — `soniox/ws-omnio.mdx`

## Palabra

Страницы — Docusaurus HTML, сконвертированы локальным скриптом в Markdown;
исходный HTML сохранён рядом (`*.html`).

- https://docs.palabra.ai/docs/streaming_api — `palabra/index.md`
- https://docs.palabra.ai/docs/streaming_api/realtime_stt — `palabra/realtime_stt.md`
- https://docs.palabra.ai/docs/streaming_api/realtime_tts — `palabra/realtime_tts.md`
- https://docs.palabra.ai/docs/streaming_api/translation_settings_breakdown — `palabra/translation_settings_breakdown.md`
- https://docs.palabra.ai/docs/streaming_api/multi_language_translation — `palabra/multi_language_translation.md`
- https://docs.palabra.ai/docs/streaming_api/management — `palabra/management.md`
- https://docs.palabra.ai/docs/streaming_api/publishing_and_receiving_audio — `palabra/publishing_and_receiving_audio.md`
- https://docs.palabra.ai/docs/streaming_api/realtime_text_translation — `palabra/realtime_text_translation.md`

## Speechmatics

- https://docs.speechmatics.com/speech-to-text/features/translation.md — `speechmatics/translation.md`
- https://docs.speechmatics.com/api-ref/realtime-transcription-websocket.md — `speechmatics/realtime-transcription-websocket.md`
- https://docs.speechmatics.com/api-ref/agent-stt-websocket.md — `speechmatics/agent-stt-websocket.md`

## ElevenLabs

- https://elevenlabs.io/docs/api-reference/realtime-translation/v-1-translation-realtime.md — `elevenlabs/realtime-translation.md` (AsyncAPI-схема внутри)
- https://elevenlabs.io/docs/asyncapi/elevenagents.yaml — `elevenlabs/elevenagents-asyncapi.yaml`
- https://elevenlabs.io/docs/asyncapi.yaml — `elevenlabs/asyncapi.yaml` (HTML-индекс спецификаций, не YAML)

## Gladia

- https://docs.gladia.io/chapters/live-stt/quickstart.md — `gladia/live-quickstart.md`
- https://docs.gladia.io/api-reference/v2/live/init.md — `gladia/live-init.md`
- https://docs.gladia.io/api-reference/v2/live/websocket.md — `gladia/live-websocket.md`
- https://docs.gladia.io/chapters/audio-intelligence/translation.md — `gladia/translation.md`

## Deepgram

- https://developers.deepgram.com/docs/voice-agent.md — `deepgram/voice-agent.md`
- https://developers.deepgram.com/docs/voice-agent-architecture.md — `deepgram/voice-agent-architecture.md`
- https://developers.deepgram.com/reference/voice-agent/voice-agent.md — `deepgram/voice-agent-reference.md`
- https://developers.deepgram.com/docs/voice-agent-feature-overview.md — `deepgram/voice-agent-features.md`
- https://developers.deepgram.com/docs/tts-websocket.md — `deepgram/tts-websocket.md`
- https://developers.deepgram.com/asyncapi.json — `deepgram/asyncapi.json`

## AssemblyAI

- https://www.assemblyai.com/docs/streaming/real-time-translation.md — `assemblyai/real-time-translation.md`
- https://www.assemblyai.com/docs/streaming/getting-started/transcribe-streaming-audio.md — `assemblyai/streaming-quickstart.md`

## xAI (Grok Voice)

- https://docs.grok.com/developers/model-capabilities/audio/speech-to-speech.md — `xai/speech-to-speech.md`
- https://docs.grok.com/cookbook/examples/live-interpreter.md — `xai/live-interpreter.md`

## Inworld

- https://docs.inworld.ai/realtime/quickstart-websocket.md — `inworld/realtime-websocket.md`
- https://docs.inworld.ai/voice/introduction.md — `inworld/voice-overview.md`

## Cartesia

Часть `docs.cartesia.ai` закрыта Vercel-checkpoint/авторизацией при прямом
скачивании; полный официальный `llms-full.txt` и доступные `.md`-страницы
сохранены. Устаревшие файлы-заглушки перезаписаны извлечёнными разделами.

- https://docs.cartesia.ai/llms-full.txt — `cartesia/llms-full.txt`
- https://docs.cartesia.ai/llms.txt — **не сохранён** (использован для навигации)
- https://docs.cartesia.ai/build-with-cartesia/stt/latest.md — `cartesia/stt-overview.md`
- https://docs.cartesia.ai/agents/introduction.md — `cartesia/agents.md`
- Из `llms-full.txt` извлечены: `cartesia/tts-websocket-basic.md`, `cartesia/compare-tts-endpoints.md`, `cartesia/stt-realtime.md`, `cartesia/tts-websocket-example.md`, `cartesia/agents-websocket.md`, `cartesia/tts-auth-and-endpoints.md`.
- `cartesia/tts-websocket-quickstart.md`, `cartesia/stt-websocket.md` — копии извлечённых разделов (заменили ошибочные ответы 429/checkpoint). Резервные `.bak` — те же ответы, можно не использовать.

## Mistral

- https://docs.mistral.ai/models/voxtral-mini-transcribe-realtime-3-1.md — `mistral/voxtral-realtime.md`
- https://docs.mistral.ai/api/endpoint/realtime/sessions.md — `mistral/realtime-sessions.md`

## Moshi (self-hosted)

- https://raw.githubusercontent.com/kyutai-labs/moshi/main/README.md — `moshi/README.md`

## Дополнительные источники

- OpenAI API docs index: https://developers.openai.com/api/llms.txt
- Gemini docs index: https://aistudio.google.com/llms.txt
- Soniox docs index: https://docs.soniox.com/llms.txt
- Speechmatics docs index: https://docs.speechmatics.com/llms.txt
- Deepgram docs index: https://developers.deepgram.com/llms.txt
- ElevenLabs docs index: https://elevenlabs.io/docs/llms.txt
- Gladia docs index: https://docs.gladia.io/llms.txt
- Cartesia docs index: https://docs.cartesia.ai/llms.txt
- Palabra sitemap: https://docs.palabra.ai/sitemap.xml
