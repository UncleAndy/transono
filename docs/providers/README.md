# Провайдеры голосового взаимодействия и синхронного перевода: анализ и план интеграции

**Дата снятия документации:** 2026-12-24
**Область:** `transono` (Rust, realtime speech translation)
**Статус:** реализованы Gemini Live, Palabra, xAI Grok Voice, Azure Voice Live, Soniox (STT-перевод + TTS-каскад), ElevenLabs Realtime Translation, Speechmatics, AssemblyAI, Gladia Live, Inworld Realtime и AWS Nova Sonic; выбор провайдера доступен в `transono --provider`; план по остальным провайдерам ниже.

Официальные документация и спецификации провайдеров сохранены рядом, в
подкаталогах `docs/providers/<provider>/`. Перечень источников и соответствие
файлам — в [`SOURCES.md`](SOURCES.md).

---

## 1. Что есть в проекте сейчас

### 1.1 Архитектура (фактическая)

```
Транспорт      core::websocket::WebSocketTransport  (tokio-tungstenite)
Протокол       core::protocol::Protocol<Command, Event>
Провайдер      core::provider::Provider -> ProviderSession::spawn(...)
Сессия         core::session::Session (send_audio / next_event / close)
Линия          line::TranslationLine<P: Provider>
Аудио          audio (CPAL/PipeWire, DSP-пайплайн, EncodedAudioFormat)
Runtime        runtime (AudioLink / AudioSplitter / AudioMixer)
Приложение     bin/transono (две линии RU↔EN, OpenAI Translation)
```

Конкретные провайдеры: `providers::openai::realtime`,
`providers::openai::translation`, `providers::google::live` (Gemini Live
Translate, 16 кГц вход / 24 кГц выход), `providers::palabra` (Palabra S2S,
настраиваемый вход / 24 кГц выход), `providers::xai` (Grok Voice,
prompt-driven интерпретатор, 24 кГц), `providers::azure` (Voice Live,
prompt-driven интерпретатор, 24 кГц) `providers::soniox` (STT-перевод с
TTS-каскадом: бинарный PCM16 на вход, base64 PCM16 24 кГц на выход) и
`providers::elevenlabs` (Realtime Translation: base64 PCM16, по умолчанию
16 кГц вход / 24 кГц выход) `providers::speechmatics` (Realtime Translation:
бинарный PCM16 на вход, текстовый перевод на выход; без синтеза речи) и
`providers::assemblyai` (Streaming + LLM Gateway: бинарный PCM16 на вход,
перевод текстом через `llm_gateway`) и `providers::gladia` (Live: `POST /v2/live`
+ WebSocket, бинарный PCM16 на вход, перевод текстом) `providers::inworld`
(Realtime: prompt-driven интерпретатор, 24 кГц PCM16 base64) и
`providers::aws_nova` (Bedrock `InvokeModelWithBidirectionalStream` через HTTP/2
с SigV4 и Amazon Event Stream фреймами: 16 кГц вход / 24 кГц выход). Все используют WebSocket и
JSON-текстовые кадры с base64 PCM16.

### 1.2 Сильные стороны, которые нужно сохранить

- Чёткое разделение `Transport` → `Protocol` → `Provider`/`ProviderSession` → `TranslationLine`.
- Абстракция провайдера уже есть: линия не знает про OpenAI, знает только `Provider`.
- Аудио-пайплайн умеет ресемплинг и конвертацию форматов; есть `EncodedAudioFormat`.
- Есть тестовый WebSocket-сервер (`src/testing/websocket_server.rs`) для контрактных тестов.
- Есть метрики задержки (`LatencyStats`) и отчёт в консольном приложении.

### 1.3 Что мешает добавлять провайдеров (ключевые разрывы)

| Разрыв | Где видно | Почему важно |
|---|---|---|
| ~~Один формат аудио на вход и выход~~ | ~~`Provider::audio_format()`~~ → `Provider::audio_formats()` | **Исправлено:** введён `AudioFormats { input, output }`; `TranslationLine::auto_configure()` строит input- и output-пайплайны по раздельным форматам; OpenAI-провайдеры переведены на `audio_formats()`. Palabra можно настроить на общие 24 кГц, для Gemini 16/24 кГц теперь выразимо. |
| Нет кодеков, кроме raw PCM (binary/base64) | `AudioCodecs::encoder/decoder` | Часть провайдеров принимает μ-law/A-law, Opus, WAV/WebM; для части это формат по умолчанию. |
| Дублирование оркестрации сессии | `openai/realtime/session.rs`, `openai/translation/session.rs` | Почти одинаковые input-task, output-pipeline, playback, cancel, latency. Каждый новый провайдер = копия 300+ строк. |
| Конфиг сессии зашит в провайдер | `OpenAITranslationConfig.lang`, `session.update` с `whisper-1` в `session.rs` | Нельзя передать source language, несколько target-языков, voice, VAD, glossary, модель транскрипции; часть параметров захардкожена. |
| Нет возможностей/метаданных провайдера | `Provider` | Приложению неоткуда узнать: есть ли звук на выходе, поддержка частичных текстов, авто-определение языка, лимит длины сессии, транспорт. |
| Бедная модель событий | `core::session_event::SessionEvent` | Нет `is_final`, языка, id сегмента, barge-in/прерывания, ошибок сессии, tool-call событий. Для текстовых переводчиков и агентов этого не хватает. |
| Ошибки уходят в `eprintln!` / `expect` | `session.rs` | Ошибка провайдера не доходит до приложения как событие; `expect("encoder missing")` — паника в рантайме. |
| Нет переподключения/keepalive | сессии | У Gemini, Soniox, Azure, AWS есть inactivity timeout/ограничение сессии; без keepalive/переподключения сессия умирает молча. |
| Аутентификация только «Bearer/заголовки» | конфиги | Нужны query-token, `xi-api-key`, Azure Entra token, ephemeral tokens, AWS SigV4. |
| ~~Нет выбора провайдера в бинарнике~~ | `bin/transono.rs` | **Исправлено:** добавлен `--provider openai\|gemini\|palabra\|xai\|azure\|soniox\|elevenlabs\|speechmatics\|assemblyai\|gladia\|inworld\|aws-nova`; языки по-прежнему фиксированы (`en` ↔ `ru`). |

---

## 2. Ландшафт провайдеров (декабрь 2026)

Ниже — только проверенные по официальной документации варианты. Для каждого
указано, что именно он даёт: **S2S-перевод** (речь → переведённая речь),
**текстовый перевод** (речь → переведённый текст, звук нужно синтезировать
отдельно), **голосовой агент** (диалог/ассистент, перевод возможен через
инструкцию, но не является отдельным API перевода).

### 2.1 Сводная таблица

| Провайдер / API | Класс | Транспорт | Вход → выход | Перевод | Примечания |
|---|---|---|---|---|---|
| **OpenAI Realtime Translation** (`gpt-realtime-translate`) | S2S-перевод | WebSocket `/v1/realtime/translations`, также WebRTC | PCM16 24 кГц mono, base64 | Да, выделенный endpoint | Уже в проекте. Не вызывает `response.create`; события `session.output_audio.delta`, `session.output_transcript.delta`, `session.input_transcript.delta`. |
| **OpenAI Realtime / GPT-Live** | Голосовой агент | WS `/v1/realtime`; новый GPT-Live — WS `/v1/live/sessions` (рекомендуется WebRTC) | PCM16 24 кГц | Через инструкцию/агента | Уже есть `RealtimeSession`; GPT-Live — другой протокол (`session.start` → `session.started`). |
| **Google Gemini Live API — Live Translate** (`gemini-4-live-translate`) | S2S-перевод | WebSocket `BidiGenerateContent` (v1beta), WebRTC/Live Interactions для агентов | вход PCM16 16 кГц; выход PCM16 24 кГц (base64) | Да, `translationConfig` | 70+ языков, только аудио, без tools; сессия закрывается после 120 с неактивности. Основной кандидат №1. |
| **Google Gemini Live API (агенты)** (`gemini-live-1`, `gemini-4-live`, …) | Голосовой агент | WebSocket `BidiGenerateContent`, Live Interactions | PCM16 | Через инструкцию | Мультимодальный, tools, VAD/barge-in; отдельный тариф/модели. |
| **Soniox** (STT-translation + TTS / Omnio) | S2S-перевод (композиция) + агент | WS `stt-rt.soniox.com/transcribe-websocket`, `tts-rt.soniox.com/tts-websocket`, `interactions-rt.soniox.com` | настраиваемый PCM/формат; TTS отдаёт base64-аудио | Да: one-way/two-way `translation` в STT-сеансе | Единый поток токенов с `translation_status` (`original`/`translation`), 60+ языков; TTS отдельным WS, можно мультиплексировать потоки по `stream_id`. |
| **Palabra** | S2S-перевод | WebSocket streaming API + WebRTC | вход PCM16LE/Opus/WAV 16–48 кГц, выход PCM16 24 кГц mono | Да, нативная S2S-трансляция | `set_task` с `input_stream`/`output_stream`/`pipeline`; события `partial_transcription`, `translated_transcription`, `output_audio_data`; `interrupt_task`; мультиязычные цели. |
| **ElevenLabs Realtime Translation** | S2S-перевод | WebSocket GET `/v1/translation/realtime` | настраиваемые `input_format`/`output_format`, base64 JSON | Да | Сейчас только enterprise-workspaces; сообщения `input_audio_chunk`, `partial_transcript`, `final_transcript`, `translation`, `audio`. |
| **Azure AI Speech — Speech Translation / Live Interpreter** | S2S-перевод | Speech SDK (WebSocket внутри), endpoint `wss://<region>.cognitiveservices.azure.com/stt/speech/universal/v2` | PCM и др. через SDK | Да: standard + Live Interpreter (авто-язык, natural voice, режим `?setfeature=llm`) | Сырой WebSocket-протокол SDK публично не описан; интеграция через SDK или через Voice Live API. |
| **Azure Voice Live API** | S2S-агент/перевод | WebSocket `wss://<resource>.services.ai.azure.com/voice-live/realtime?api-version=2026-04-10&model=...` | PCM16 24 кГц | Через модель/инструкцию; события совместимы с Azure OpenAI Realtime | Сырой WS, Bearer Azure AD token; модели GPT realtime, Phi4-mm и др., голоса Azure TTS. Кандидат для прямой WS-интеграции без SDK. |
| **xAI Grok Voice** | Голосовой агент / prompt-interpreter | WebSocket `wss://api.grok.com/v1/realtime?model=grok-voice-latest` | PCM/PCMU/PCMA/Opus; 8–48 кГц; JSON base64 или binary | Через инструкцию (есть официальный пример Live Interpreter) | OpenAI-подобные события (`session.update`, `input_audio_buffer.append`, `response.output_audio.delta`), server VAD, tools, session resumption. |
| **AWS Nova Sonic** (Bedrock) | S2S-агент / prompt-перевод | HTTP/2 bidirectional event stream (`InvokeModelWithBidirectionalStream`), **не WebSocket** | вход PCM16 16 кГц, выход PCM16 24 кГц | Через инструкцию; отдельного translation endpoint нет | JSON-события внутри бинарного потока: `sessionStart`, `contentStart`, `audioInput`, `audioOutput`, `textOutput`, `contentEnd`, `sessionEnd`; SigV4; лимит сессии 8 мин; есть Rust SDK. |
| **Speechmatics Realtime Translation** | Текстовый перевод | WebSocket `wss://global.rt.speechmatics.com/v2/` (региональные endpoint) | PCM16LE/PCM32LE/μ-law, 16 кГц+ | Да: `translation_config.target_languages` (до 5), `enable_partials` | Возвращает `AddPartialTranslation` / `AddTranslation` (текст), без синтеза речи; нужен TTS-каскад. Очень прозрачный протокол. |
| **Gladia Live** | Текстовый перевод | REST init + WebSocket (v2 live) | PCM/WAV 16 кГц+ | Да: `realtime_processing.translation` + `translation_config.target_languages` | Отдаёт события перевода текстом (`translation`), без аудио; поддержка нескольких целевых языков; нужен TTS. |
| **AssemblyAI Streaming + LLM Gateway** | Текстовый перевод | WebSocket `wss://streaming.assemblyai.com/v3/ws` | PCM16 16 кГц | Да, через `llm_gateway` с промптом перевода по завершении хода | Возвращает `Turn` и `LLMGatewayResponse` на том же WS; переводит только финальные ходы, без TTS. |
| **Deepgram Voice Agent** | Голосовой агент | WebSocket `wss://agent.deepgram.com/` (API ref: `/v1/agent/converse`) | бинарное аудио; настраиваемые STT/TTS/LLM | Через промпт/выбор LLM; отдельного translation API нет | Один WS: Listen + Think + Speak; события `Settings`, `ConversationText`, `Audio`, function call; также Flux STT и TTS WS. |
| **Cartesia** | Голосовой агент + TTS/STT | WebSocket `/tts/websocket`, `/stt/websocket`, `/stt/turns/websocket`, Managed Agents | PCM/μ-law/Opus и др. | Отдельного перевода нет; строится каскад/агент | Документация части страниц закрыта авторизацией; полный `llms-full.txt` сохранён. |
| **Inworld Realtime** | Голосовой агент | WebSocket `wss://api.inworld.ai/api/v1/realtime/session?key=...&protocol=realtime` | PCM16 24 кГц | Через инструкцию | События в стиле OpenAI Realtime (`session.update`, `input_audio_buffer.append`, `response.output_audio.delta`); STT+LLM+TTS в одном WS. |
| **Soniox Omnio** | Голосовой агент | WebSocket `wss://interactions-rt.soniox.com/v1/interactions-websocket` | raw audio (mulaw/pcm и др.) | Через инструкцию/инструменты | Бинарный вход + JSON события/инструменты/состояние; создание/возобновление интеракции. |
| **Mistral Voxtral Mini Transcribe Realtime** | STT-компонент | Realtime sessions API | потоковое аудио | Нет (только транскрипция) | Может быть входным звеном каскада STT → MT → TTS. |
| **Moshi (Kyutai, self-hosted)** | Локальный S2S-диалог | Локальный сервер (WebSocket/WebRTC-клиенты Kyutai) | потоковое аудио | Не перевод; диалог | Полнодуплексная речь-в-речь модель; полезен как self-hosted агент, не как готовый переводчик. |
| **Self-hosted каскад** (Whisper/faster-whisper + NLLB/SeamlessM4T + Piper/Kokoro) | Локальный перевод | Локальный процесс / OpenAI-совместимый WS | PCM | Да (STT → MT → TTS) | Не облачный провайдер, но закрывает требования приватности/офлайна; интегрируется как ещё один `Provider`/каскад. |

### 2.2 Семейства протоколов

1. **WebSocket + JSON-текст (base64 PCM)** — самый распространённый:
   OpenAI Realtime/Translation, Gemini Live, ElevenLabs Translation,
   Palabra (JSON), Soniox (JSON-конфиг + бинарное аудио), xAI, Inworld,
   Deepgram (JSON control + binary audio), Speechmatics (JSON control + binary audio).
2. **WebSocket + JSON control + сырые бинарные аудиокадры** — Soniox STT/TTS,
   Speechmatics, Deepgram, Gladia, AssemblyAI, Palabra STT, Cartesia STT.
3. **WebRTC** — OpenAI Realtime/GPT-Live, Gemini Live Interactions,
   Palabra, Soniox Omnio. Для `transono` это отдельный транспорт (не приоритет
   для серверного/настольного микшера, но нужно для браузерных сценариев).
4. **HTTP/2 bidirectional streaming + event stream** — AWS Nova Sonic
   (`InvokeModelWithBidirectionalStream`), SigV4-подпись, не WebSocket.
5. **SDK-опосредованный WebSocket** — Azure Speech Translation / Live
   Interpreter: публичный контракт — SDK-события, не сырой wire-protocol;
   для прямого WS есть Azure Voice Live API (OpenAI-совместимые события).
6. **REST-init + WebSocket** — Gladia (POST сессии → WS URL), отчасти Azure
   (ephemeral token/регион), AssemblyAI (query-параметры + WS).

### 2.3 Аутентификация

| Схема | Кто использует |
|---|---|
| `Authorization: Bearer <API key>` | OpenAI, Soniox (HTTP), Speechmatics, xAI (API key), Gladia, Inworld (Basic/ключи) |
| Свой заголовок | ElevenLabs (`xi-api-key`), Deepgram (`Authorization: <key>` без Bearer), Palabra (`Authorization`) |
| Query-параметр | Palabra (`token=`), Gemini (`?key=`), AssemblyAI (параметры коннекта) |
| Ephemeral/short-lived token | OpenAI (client secret), Gemini (constrained token), xAI (`xai-client-secret.<token>` subprotocol), Inworld (session token) |
| Облачный OAuth | Azure (Entra token, scope `https://ai.azure.com/.default`), AWS (SigV4) |

Вывод: в `core` нужен единый `AuthConfig`/билдер HTTP-запроса, а не
провайдер-специфичные заголовки в каждом конфиге.

---

## 3. Целевая архитектура для мультипровайдерности

Принцип из `docs/architecture/00-philosophy.md` — не плодить абстракции без
необходимости. Поэтому предлагается **не** вводить универсальный «протокол
всех протоколов», а сделать следующее:

### 3.1 Расширить контракт `Provider` минимально

```rust
pub struct AudioFormats {
    pub input: EncodedAudioFormat,
    pub output: EncodedAudioFormat,
}

pub struct SessionParams {
    pub source_language: LanguageSpec,   // Auto | Lang(tag)
    pub target_languages: Vec<Language>,
    pub output: TranslationOutput,       // Audio | TextOnly | AudioAndText
    pub voice: Option<String>,
    pub turn_detection: TurnDetection,
    pub glossary: Option<Glossary>,
}

pub trait Provider {
    type Session: ProviderSession;

    fn descriptor(&self) -> ProviderDescriptor; // id, capabilities, transport
    fn audio_formats(&self) -> AudioFormats;
    async fn create_session(&self, params: SessionParams) -> Result<Self::Session>;
}
```

- `ProviderDescriptor` (id, display name, `SupportedModes`, `max_session_duration`,
  `supports_partials`, `supports_source_transcript`, `supports_multi_target`,
  `supports_barge_in`, `requires_tts_cascade`) нужен приложению для выбора
  провайдера и корректной обработки событий.
- `audio_formats()` уже добавлен вместо `audio_format()`; `TranslationLine::auto_configure()`
  строит input-пайплайн с `input`, output-пайплайн с `output`. Это критично для
  Gemini (вход 16 кГц, выход 24 кГц; для Palabra можно выбрать общие 24 кГц).
- `create_session(params)` — конфиг сессии формируется из общих параметров,
  а не зашивается в `OpenAITranslationConfig`/`session.update`.

### 3.2 Выделить общий движок сессии

Из двух `openai/*/session.rs` вынести одинаковую часть в
`core/session_runner.rs` (или `core/engine.rs`):

- захват `capture_stream` → input-пайплайн → кодирование → отправка;
- чтение событий → маппинг в `SessionEvent` → output-пайплайн → `playback_sink`;
- `CancellationToken`, статистика задержек, `event_tx`;
- keepalive-тик и watchdog по inactivity timeout (опционально через capabilities);
- переподключение (позже) с восстановлением сессии, если провайдер это умеет.

Провайдерный модуль тогда содержит только:
`config.rs` (endpoint/auth/params), `protocol.rs` (serde-типы и маппинг),
`session.rs` (малое состояние протокола: handshake, send_audio, map_event).
Никаких копий input/output-циклов.

Важно: ошибки — через `CoreError`/событие `SessionEvent::Error`, без
`eprintln!` и без `expect(...)` в продакшн-пути.

### 3.3 Расширить модель событий

Минимально достаточно:

```rust
pub enum SessionEvent {
    SessionStarted(String),
    SessionConfigured(String),
    Audio(Audio),
    InputText(TranscriptChunk),   // { text, is_final, language }
    Text(TranscriptChunk),        // перевод/ответ: { text, is_final, language, kind }
    SpeechStarted,
    SpeechStopped,
    RequestStarted / RequestFinished,
    ResponseStarted / ResponseFinished,
    Interrupted,                  // barge-in / ответ отменён
    ToolCall(ToolCallEvent),      // для агентского режима (позже)
    Error(SessionError),          // нефатальная/фатальная ошибка
    Closed(CloseReason),
}
```

Чтобы не ломать существующих потребителей (`ConsoleApp`), старые варианты
можно сохранить, а новые добавить в отдельном этапе с адаптером; либо
сразу перейти на структурированные варианты и поправить `console`.

### 3.4 Аудио-кодеки

- `EncodedAudio` сейчас пропускает только PCM — расширить:
  - PCM16LE/BE, PCM32/F32 (если ещё нет);
  - G.711 μ-law/A-law (нужны для части провайдеров и телефонии);
  - Opus (feature-gated, если целевой провайдер требует Opus; не тащить в
    hot path обязательным);
  - контейнеры WAV/WebM — только для провайдеров, где это входной формат
    (Palabra/Gladia), декодирование на сетевой стороне, не в audio callback.
- Кодирование/декодирование base64 и JSON — в сетевой задаче; аудио-поток
  не должен аллоцировать (проверить переиспользование буферов в новом движке).

### 3.5 Аутентификация и HTTP-запрос

Добавить общий `Auth`/`Endpoint` helper:

```rust
pub enum Auth {
    Bearer(String),
    Header { name: String, value: String },
    Query { name: String, value: String },
    None,
}
```

Azure OAuth и AWS SigV4 не вписывать в общий enum насильно: для них
отдельные транспортные/провайдерные модули (Azure Voice Live — Bearer-токен,
получаемый приложением; AWS — подпись запроса).

---

## 4. План подключения провайдеров (по этапам)

### Этап 0. Подготовка контракта (без новых провайдеров)

1. Зафиксировать `AudioFormats` (input/output), `SessionParams`,
   `ProviderDescriptor`, `SessionEvent` v2.
2. Вынести общий session-runner; перевести на него `openai/realtime` и
   `openai/translation` без изменения поведения.
3. Убрать хардкод `whisper-1` и `lang` из сессии: параметры приходят из
   `SessionParams`/конфига.
4. Расширить `TranslationLine::auto_configure()` на раздельные форматы.
5. Добавить кодеки: PCM16 16 кГц (уже через формат), μ-law/A-law; при
   необходимости Opus.
6. Контрактные тесты: JSON-фикстуры из официальной документации →
   encode/decode → `SessionEvent`; mock-WS тест полного цикла; тесты
   форматов.
7. CLI: выбор провайдера и языков (`--provider`, `--source`, `--target`,
   env-переменные), дефолт — текущий OpenAI Translation.

**Критерий выхода:** оба существующих OpenAI-провайдера работают через общий
движок; тесты зелёные; новых зависимостей в hot path нет.

### Этап 1. Нативные S2S-переводчики по WebSocket

Порядок по соотношению «ценность / объём работы»:

1. **Gemini Live Translate** (`gemini-4-live-translate`, `BidiGenerateContent`).
   - `setup` с `translationConfig { target_language_code, echo_target_language }`,
     `responseModalities: ["AUDIO"]`, input/output transcription.
   - вход 16 кГц PCM16, выход 24 кГц PCM16 (проверить раздельные форматы!).
   - события: `setupComplete`, `serverContent.modelTurn.parts[].inlineData.data`
     (audio), `inputTranscription`, `outputTranscription`, `goAway`, ошибки.
   - таймаут неактивности 120 с → keepalive/переподключение или явное закрытие.
2. **Soniox** (`stt` + `translation` + `tts`).
   - STT WS: стартовый JSON с `translation` (`one_way`/`two_way`), бинарные
     кадры; токены с `translation_status`; `ping`/`keepalive`, reconnect.
   - TTS WS: отдельный `stream_id` на целевой язык; можно подключить как
     отдельный `TtsSession` (этап 2) или пока text-only + внешний TTS.
3. **ElevenLabs Realtime Translation**.
   - query-параметры + `xi-api-key`; `input_audio_chunk` (base64) и
     `end_of_stream`; события `session_started`, `partial_transcript`,
     `final_transcript`, `translation`, `audio`, ошибки.
   - учесть ограничение enterprise-workspaces.
4. **Palabra**.
   - WS streaming API, `set_task` → ждать `task_status` (`running`);
     `input_audio_data` base64 чанками ~320 мс; события
     `output_audio_data`, `translated_transcription`,
     `partial_translated_transcription`, `turn_changed`; `interrupt_task`.
   - входной формат/частота из `set_task`, выход 24 кГц mono.

**Критерий выхода:** минимум два новых провайдера проходят end-to-end
(речь → перевод → воспроизведение) на двух линиях RU↔EN; контрактные тесты
покрывают все используемые события; задержка и качество измерены на одном
стенде.

### Этап 2. Текстовые переводчики + каскад TTS; Azure

Добавить абстракцию каскада: `TranslationSession` с текстовым выходом →
`TtsSession` (стриминговый синтез) → `playback_sink`. Не смешивать с нативным
S2S-провайдером: для приложения это тот же `Provider`, но
`capabilities.requires_tts_cascade = true`.

1. **Speechmatics Realtime Translation** — самый простой протокол:
   `StartRecognition` с `translation_config`, бинарный вход,
   `AddPartialTranslation`/`AddTranslation`; TTS-провайдер на выбор
   (Cartesia, Deepgram, ElevenLabs, Palabra, Azure TTS, Soniox TTS).
2. **Gladia Live** — init-сессия + WS, `realtime_processing.translation`.
3. **AssemblyAI Streaming + LLM Gateway** — перевод по финальным ходам.
4. **Azure**:
   - приоритетно **Voice Live API** (сырой WS, OpenAI-совместимые события,
     PCM16 24 кГц, модели GPT realtime) — ложится на существующий WS-стек;
   - **Live Interpreter / Speech Translation** через Speech SDK — только если
     нужен именно этот режим; потребуется либо FFI/биндинг к Speech SDK, либо
     отдельный процесс-адаптер (в Rust SDK нет официального).
5. Добавить TTS-сессию как отдельный тип (`providers/tts/...`):
   Cartesia Sonic, Deepgram, ElevenLabs, Palabra TTS, Soniox TTS, Azure TTS.

**Критерий выхода:** каскад работает на одном текстовом переводчике и одном
TTS; переключение TTS конфигом; отсутствие двойной задержки хуже согласованного
порога (замер до/после).

### Этап 3. Голосовые агенты и интерактивность

Здесь появляется новая функция — не только перевод, но и голосовое
взаимодействие (ответы ассистента, инструменты, прерывания).

1. Расширить события: `Interrupted`, `ToolCall`, `ResponseStarted/Finished`,
   `SpeechStarted/Stopped`; команды `Cancel`/`Interrupt`.
2. Провайдеры-агенты:
   - OpenAI Realtime (уже есть) + GPT-Live (`/v1/live/sessions`);
   - xAI Grok Voice (OpenAI-подобный WS, есть рецепт Live Interpreter);
   - Deepgram Voice Agent;
   - Inworld Realtime;
   - Soniox Omnio;
   - Cartesia Managed Agents.
3. Явно разделить режимы в приложении:
   `Mode::Interpreter` (перевод) и `Mode::Assistant` (диалог/агент).
   Промпт-интерпретаторы (xAI, Nova Sonic) помечать как
   `prompt_based_translation`, а не как нативный перевод.

### Этап 4. Не-WebSocket транспорт и self-hosted

1. **AWS Nova Sonic**: отдельный транспорт `Http2BidiTransport` (HTTP/2 +
   SigV4 + JSON-события внутри eventstream-чанков). Не пытаться втиснуть в
   `WebSocketTransport`. Учесть лимит 8 минут и переподключение.
2. **Self-hosted**: Moshi (локальный сервер), SeamlessM4T/Whisper+MT+TTS
   каскад, OpenAI-совместимые локальные WS-эндпоинты. Реализовать как
   отдельный `providers::local` с конфигом URL/процесса.
3. **WebRTC** (OpenAI/Gemini/Palabra) — только если появится браузерный
   сценарий; для текущего настольного микшера достаточно WS.

---

## 5. Матрица приоритетов (что делать первым)

| Приоритет | Провайдер | Причина |
|---|---|---|
| P0 | Gemini Live Translate | Нативный S2S, один WS, JSON, 70+ языков; сразу проверяет раздельные input/output форматы. |
| P0 | Soniox (STT translation + TTS) | Нативный перевод + прозрачные токены/статусы; хорошо ложится на существующий `Protocol`. |
| P1 | Palabra | Нативный S2S с управлением очередью/прерыванием; есть WS и WebRTC. |
| P1 | ElevenLabs Realtime Translation | Нативный S2S, простой JSON; но enterprise-ограничение. |
| P1 | Azure Voice Live | Сырой WS, OpenAI-совместимые события; альтернатива SDK-пути. |
| P2 | Speechmatics + TTS | Самый чистый текстовый WS-протокол; закрывает класс «перевод текстом». |
| P2 | Gladia / AssemblyAI | Текстовая альтернатива; простая интеграция в каскад. |
| P2 | xAI Grok Voice | Голосовой агент + готовый рецепт интерпретатора; проверяет prompt-режим. |
| P3 | Deepgram / Inworld / Cartesia Agents | Голосовые агенты; нужна модель tools/barge-in. |
| P3 | AWS Nova Sonic | Иной транспорт (HTTP/2 SigV4) — отдельный этап. |
| P3 | Self-hosted (Moshi/Seamless) | Приватность/офлайн; отдельный контур. |

---

## 6. Тестирование и приёмка

1. **Контрактные тесты протоколов (без сети):** фикстуры реальных JSON из
   официальной документации → `decode` → проверка маппинга в `SessionEvent`;
   `encode` команд → сверка с эталонным JSON. Никаких `#[ignore]`: тесты
   всегда выполняются на фикстурах.
2. **Mock WebSocket-интеграция:** `src/testing/websocket_server.rs` поднимает
   сервер, эмулирующий handshake, приём аудио, выдачу текста и аудио,
   закрытие/ошибку, таймаут. Проверяем: запуск линии, отмену, остановку,
   отсутствие паник, корректный маппинг задержек.
3. **Живые smoke-тесты:** только при наличии ключей в env (например,
   `GEMINI_API_KEY`, `SONIOX_API_KEY`); если ключа нет — тест завершается
   успешно без сетевых вызовов (не `#[ignore]`).
4. **Аудио-конверсия:** unit-тесты input 16k→output 24k, стерео/моно,
   μ-law/A-law, проверка отсутствия дрейфа буферов; проверить раздельные
   форматы на `TranslationLine`.
5. **Стенд RU↔EN:** две линии, реальные устройства (через `transonovirt`),
   замер `LatencyStats` и прослушивание; зафиксировать метрики до/после.
6. **Долгий прогон:** 10–15 минут на провайдера с keepalive/переподключением;
   проверить отсутствие утечек/дропов и корректное завершение по `q`.

---

## 7. Риски и решения, требующие подтверждения

- **Раздельные форматы input/output** — уже реализованы (`Provider::audio_formats()`,
  `AudioFormats { input, output }`, раздельные пайплайны в `TranslationLine`,
  отдельные encoder/decoder в OpenAI-сессиях). Риск закрыт; проверено тестами. Нужно согласовать API-изменение
  (ломает текущий `audio_format()`).
- **Изменение `SessionEvent`** — затронет `ConsoleApp` и внешних потребителей
  библиотеки; предложить backward-compatible вариант или согласованную
  версию API.
- **Azure Live Interpreter** — публичного сырого WebSocket-протокола нет;
  выбор: Voice Live API (WS) или SDK-адаптер (сложнее, зависимость от
  нативного SDK).
- **AWS Nova Sonic** — принципиально другой транспорт (HTTP/2 + SigV4);
  выделять в отдельный модуль, не ломая WS-ядро.
- **ElevenLabs** — Realtime Translation доступен только enterprise;
  проверить наличие доступа до начала работ.
- **Лимиты и стоимость**: Gemini закрывает сессию после 120 с без сообщений;
  Nova Sonic — 8 минут; у ряда провайдеров лимиты конкурентности; нужен
  keepalive и политика переподключения.
- **Качество/задержка**: промпт-интерпретаторы (xAI, Nova Sonic) не равны
  выделенным translation-моделям; хранить это в `ProviderDescriptor` и не
  смешивать в отчётах.
- **Границы правок**: по правилу проекта изменения в `transono` (общая
  библиотека) согласуются с владельцем; данный документ — только план и
  собранная документация.

---

## 8. Что сохранено в `docs/providers/`

- `openai/` — Realtime guides, Realtime Translation, WebSockets, client/server events.
- `google-gemini/` — Live API overview, Live Translate, WebSocket quickstart, Live Interactions, BidiGenerateContent reference, модель `gemini-4-live-translate`.
- `azure/` — Speech Translation, how-to translate, Live Interpreter, Voice Live overview/how-to.
- `aws-nova/` — Nova Sonic bidirectional streaming, Nova 2 getting started, API reference `InvokeModelWithBidirectionalStream`, пример S2S.
- `soniox/` — Speech Translation, real-time translation, STT/TTS WebSocket API, Omnio.
- `palabra/` — streaming API: STT, TTS, realtime text translation, `set_task`/management, multi-language, publishing/receiving audio.
- `speechmatics/` — Realtime Translation, realtime transcription WebSocket API, Agent STT.
- `elevenlabs/` — Realtime Translation (AsyncAPI/WebSocket), ElevenAgents AsyncAPI.
- `gladia/` — live STT init/WebSocket, translation.
- `deepgram/` — Voice Agent docs/reference, AsyncAPI, TTS WebSocket.
- `assemblyai/` — Real-time Translation, streaming quickstart.
- `xai/` — Grok Voice speech-to-speech, Live Interpreter recipe.
- `inworld/` — Realtime WebSocket quickstart, voice overview.
- `cartesia/` — `llms-full.txt`, TTS WebSocket examples/endpoints, STT realtime, Agents overview/WebSocket.
- `mistral/` — Voxtral realtime model card, realtime sessions.
- `moshi/` — README (self-hosted full-duplex speech model).

Часть страниц сохранена как raw HTML (`palabra/*.html`, `azure/voice-live*.html`)
из-за того, что исходные сайты отдают HTML; рядом лежат сконвертированные
Markdown-версии. Для Cartesia часть страниц закрыта авторизацией — полный
`llms-full.txt` и доступные `.md`-страницы сохранены; это отмечено в
`SOURCES.md`.
