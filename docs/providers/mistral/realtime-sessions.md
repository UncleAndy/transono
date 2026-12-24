# Realtime Sessions

Source: /api/endpoint/realtime/sessions

> Realtime - Sessions API.

## Realtime Sessions Endpoints

Realtime - Sessions API.

### <b>POST</b> /v1/client/sessions \{#operation-create_client_session_v1_client_sessions_post\}

_Create Client Session_

Create a client session. Requires the `create_client_session` permission.

TypeScript

```typescript
import { Mistral } from "@mistralai/mistralai";

const mistral = new Mistral({
  apiKey: "MISTRAL_API_KEY",
});

async function run() {
  const result = await mistral.realtime.sessions.create({
    purpose: "realtime",
    model: "Ranchero",
  });

  console.log(result);
}

run();

```

Python

```python
from mistralai.client import Mistral
import os

with Mistral(
    api_key=os.getenv("MISTRAL_API_KEY", ""),
) as mistral:

    res = mistral.realtime.sessions.create(request={
        "purpose": "realtime",
        "model": "Ranchero",
    })

    # Handle response
    print(res)

```

cURL

```curl
curl https://api.mistral.ai/v1/client/sessions \
 -X POST \
 -H 'Authorization: Bearer YOUR_APIKEY_HERE' \
 -H 'Content-Type: application/json' \
 -d '{
  "model": "ipsum eiusmod"
}'
```

#### Request Example \{#operation-create_client_session_v1_client_sessions_post_request-examples\}

```json
{
  "model": "ipsum eiusmod"
}
```

#### Request Body \{#operation-create_client_session_v1_client_sessions_post_request\}

<FrontMatterDisplayType
/>

##### CreateRealtimeSessionRequest \{#operation-create_client_session_v1_client_sessions_post_request_createrealtimesessionrequest\}

Payload used to create realtime client sessions.

###### metadata \{#operation-create_client_session_v1_client_sessions_post_request_createrealtimesessionrequest_metadata\}

Request metadata applied to the realtime session, as if sent in the `x-metadata` header.

###### model \{#operation-create_client_session_v1_client_sessions_post_request_createrealtimesessionrequest_model\}

###### purpose \{#operation-create_client_session_v1_client_sessions_post_request_createrealtimesessionrequest_purpose\}

_Default Value:_ `"realtime"`

###### ttl_seconds \{#operation-create_client_session_v1_client_sessions_post_request_createrealtimesessionrequest_ttl_seconds\}

#### Responses Examples \{#operation-create_client_session_v1_client_sessions_post_responses-examples\}

201

```json
{
  "client_secret": {
    "expires_at": "2025-10-07T20:56:01.974Z",
    "value": "ipsum eiusmod"
  },
  "expires_at": "2025-10-07T20:56:01.974Z",
  "purpose": "realtime"
}
```

#### Server-Side Events \{#operation-create_client_session_v1_client_sessions_post_responses\}

201

Successful Response

<ExpandableProperty
typeAnnotations={[{"title":"required","variant":"warning"}]}
hasExpandableContent={true}
expandByDefault={false}

###### client_secret \{#operation-create_client_session_v1_client_sessions_post_responses_201_application-json_client_secret\}

##### ClientSecret \{#operation-create_client_session_v1_client_sessions_post_responses_201_application-json_client_secret_clientsecret\}

###### expires_at \{#operation-create_client_session_v1_client_sessions_post_responses_201_application-json_client_secret_clientsecret_expires_at\}

###### value \{#operation-create_client_session_v1_client_sessions_post_responses_201_application-json_client_secret_clientsecret_value\}

###### expires_at \{#operation-create_client_session_v1_client_sessions_post_responses_201_application-json_expires_at\}

###### object \{#operation-create_client_session_v1_client_sessions_post_responses_201_application-json_object\}

_Default Value:_ `"client.session"`

###### purpose \{#operation-create_client_session_v1_client_sessions_post_responses_201_application-json_purpose\}

Supported purposes for client sessions.
