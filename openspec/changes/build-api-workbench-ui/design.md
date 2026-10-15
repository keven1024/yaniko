# Design

## Context

See `proposal.md` for motivation. The frontend is a Vite/React application using `HashRouter`, Tailwind, shadcn/ui components, and an existing responsive Sidebar. An Accordion component is already available. The backend accepts HTTP requests on dynamic `/{method}` paths, where `method` is the HTTP verb and command segments in the remaining path configure the mock response. WebSocket upgrades are handled at `/ws`; after connecting, clients send command strings as text messages. There are no management or aggregate-statistics APIs.

## Goals / Non-Goals

**Goals:**
- Keep the request configuration and results visible together in a responsive two-column workbench.
- Exercise the existing runtime endpoints directly from the browser.
- Make generated HTTP command URLs inspectable and easy to copy.
- Preserve useful results and errors in collapsible panels.

**Non-Goals:**
- Persisting named requests or managing server-side endpoint definitions.
- Adding webhook support, request-log APIs, or global statistics.
- Building a general-purpose API client with collections, environments, or authentication management.

## Decisions

1. **Keep the existing app shell and routes.** Extend the current HashRouter routes and Sidebar for Overview, HTTP, and WebSocket. Use the installed shadcn/ui components, including Accordion, rather than introducing another component system or routing dependency.

2. **Use a shared two-pane workbench pattern.** Each transport page places request configuration and actions in the left pane, with response or event details in the right pane. On narrow screens the panes stack vertically. HTTP response sections use Accordion; WebSocket history uses one collapsible item per event/message so later traffic remains inspectable.

3. **Build HTTP requests from the backend's current path protocol.** The method selector chooses the HTTP verb. The URL field represents the backend origin and route, and command controls append supported path segments such as status, headers, response body, delay, encoding, and stream mode. Keep the outbound request body separate from the command-configured mock response body because the backend treats these differently. Display the generated URL before sending. Preserve the backend's escaped delimiter rules when serializing command values; do not silently discard characters used in body or header values.

4. **Use browser-native HTTP and WebSocket APIs.** Send HTTP requests with `fetch`, measuring elapsed time and collecting status, headers, and response text. Connect using `WebSocket`; send command strings as text and record open, message, error, and close events. Disable or explain actions that are unavailable in the current connection state. This avoids adding a client library for two protocols already supported by the browser.

5. **Route local browser traffic through the Vite development proxy.** Proxy HTTP runtime paths and `/ws` to the backend during development, allowing the UI to use same-origin relative URLs and avoiding local cross-origin restrictions. In production, deployment must route the frontend and these runtime paths through one origin or configure backend cross-origin access. Keep this deployment assumption explicit rather than adding a new backend CORS policy in this UI change.

6. **Keep Overview static.** It introduces the product and links to the two workbenches. It does not fetch `/health` or represent server-wide metrics, since no aggregate API exists.

## Risks / Trade-offs

- [Command path delimiters can appear in user-provided values] → Serialize command segments using the backend's escaping rules and show the final URL so users can verify what will be sent.
- [Cross-origin HTTP requests can be blocked outside the local proxy setup] → Use the development proxy and document same-origin routing or CORS as a production deployment requirement.
- [HTTP response bodies may be non-JSON or streaming] → Read and display response text without requiring JSON parsing; identify stream responses and retain a readable result/error state.
- [A WebSocket can close while messages are being sent] → Derive available actions from the current socket state and record close/error events in the history.

## Migration Plan

No data migration is needed. Start the backend and frontend with the existing development workflow, then use the frontend proxy to exercise HTTP and WebSocket runtime routes. Rollback consists of reverting the frontend workbench and proxy changes; backend endpoint behavior and stored data are not changed.
