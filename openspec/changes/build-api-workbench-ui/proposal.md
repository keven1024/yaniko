# Proposal

## Why

Yaniko already serves dynamic HTTP mock responses and a WebSocket endpoint, but the frontend is still a placeholder, so users have no convenient way to configure requests and inspect results. A shadcn/ui workbench will make the existing runtime behavior discoverable and testable from the browser.

## What Changes

- Add a static Overview page introducing Yaniko and linking users to the HTTP and WebSocket workbenches.
- Add an HTTP workbench with a method selector, URL and request options on the left, and collapsible response details on the right.
- Add a WebSocket workbench with connection controls and command/message input on the left, and a collapsible event and message history on the right.
- Use the existing HTTP command URL format and `/ws` runtime endpoint; this change does not add management CRUD, webhook, or server-wide statistics APIs.
- Organize navigation for Overview, HTTP, and WebSocket using the existing shadcn/ui Sidebar.

## Capabilities

### New Capabilities

- `api-testing-workbench`: Browser UI for introducing Yaniko and exercising its existing HTTP and WebSocket mock endpoints.

### Modified Capabilities

None.

## Impact

- Frontend routes, sidebar, pages, and shadcn/ui components under `front/src/`.
- Browser HTTP requests to the existing dynamic `/{method}` routes and WebSocket connections to `/ws`.
- Frontend development server configuration may need a proxy so browser requests can reach the backend during local development. Production deployments must provide same-origin routing or suitable cross-origin access.
