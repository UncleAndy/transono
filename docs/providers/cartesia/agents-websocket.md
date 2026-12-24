# Connect via WebSocket
Source: https://docs.cartesia.ai/api-reference/agents/agent-websocket

Stream audio and events between an application and a Managed Agent. Server applications authenticate with `X-API-Key`. Browser and mobile applications should create a trusted session on their server and pass the returned single-use token in the `access_token` query parameter. That parameter also accepts existing generic agent tokens, but only the call-bound session credential carries trusted session values. See the [WebSocket guide](/line/integrations/websocket-api) for setup, limits, and audio handling.


# Cancel Call Batch
Source: https://docs.cartesia.ai/api-reference/agents/call-batches/cancel-call-batch

latest.yml POST /agents/calls/batches/{batch_id}/cancel
Stops dialing the batch's queued calls. Calls already in flight are left to finish. Idempotent.

# Create Call Batch
Source: https://docs.cartesia.ai/api-reference/agents/call-batches/create-call-batch

latest.yml POST /agents/calls/batches
Queues a batch of outbound calls. Calls are issued gradually, subject to the organization's and the batch's concurrency limits.

# Get Call Batch
Source: https://docs.cartesia.ai/api-reference/agents/call-batches/get-call-batch

latest.yml GET /agents/calls/batches/{batch_id}
Retrieves a batch and the current status of each of its recipients.

# List Call Batches
Source: https://docs.cartesia.ai/api-reference/agents/call-batches/list-call-batches

latest.yml GET /agents/calls/batches

# Retry Call Batch
Source: https://docs.cartesia.ai/api-reference/agents/call-batches/retry-call-batch

latest.yml POST /agents/calls/batches/{batch_id}/retry
Re-queues the batch's recipients whose latest call attempt failed or went unanswered, so the dispatcher dials them again. Recipients that successfully completed their call are left untouched. A cancelled batch cannot be retried.

# Cancel Call
Source: https://docs.cartesia.ai/api-reference/agents/calls/cancel-call

latest.yml POST /agents/calls/{call_id}/cancel
Terminates an active call. Only calls in the `started` status can be cancelled; the call ends with end reason `api_cancelled`.

Cancelling ends the call but does not delete its data. To delete a call's sensitive data after it ends, use `DELETE /agents/calls/{call_id}`.

# Create Outbound Call
Source: https://docs.cartesia.ai/api-reference/agents/calls/create-outbound-call

latest.yml POST /agents/calls

# Delete Call
Source: https://docs.cartesia.ai/api-reference/agents/calls/delete-call

latest.yml DELETE /agents/calls/{call_id}
Deletes the sensitive data for a call, including the transcript, audio recordings, and logs. The call record is retained with non-sensitive operational metadata; deleted fields are omitted from subsequent API responses, and `redacted_at` marks when deletion occurred. Deletion cannot be undone.

Only completed or failed calls can be deleted. Cancel an active call first via `POST /agents/calls/{call_id}/cancel`.

# Download Call Audio
Source: https://docs.cartesia.ai/api-reference/agents/calls/download-call-audio

latest.yml GET /agents/calls/{call_id}/audio

# Get Call
Source: https://docs.cartesia.ai/api-reference/agents/calls/get-call

latest.yml GET /agents/calls/{call_id}

# List Calls
Source: https://docs.cartesia.ai/api-reference/agents/calls/list-calls

latest.yml GET /agents/calls
Lists an agent's calls, or the calls placed for one outbound call batch. One of `agent_id` or `batch_id` is required.

# Create Agent
Source: https://docs.cartesia.ai/api-reference/agents/create

latest.yml POST /v1/agents
Creates an agent and its initial configuration version

# Create WebRTC Session
Source: https://docs.cartesia.ai/api-reference/agents/create-webrtc-session

latest.yml POST /v1/agents/webrtc/{agent_id}/sessions
Creates a WebRTC session on your trusted server and returns credentials for the browser to join. Authenticate this request with an API key; access tokens, including returned session tokens, cannot create sessions.

# Create WebSocket Session
Source: https://docs.cartesia.ai/api-reference/agents/create-websocket-session

latest.yml POST /v1/agents/websocket/{agent_id}/sessions
Creates a call-bound WebSocket session on your trusted server and returns a session token for the browser to connect. Authenticate this request with an API key; access tokens, including returned session tokens, cannot create sessions.

