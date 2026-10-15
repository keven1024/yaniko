# Tasks

## 1. App shell and Overview

- [x] 1.1 Add Overview, HTTP, and WebSocket routes and sidebar navigation using the existing router and shadcn/ui Sidebar; verify each navigation item opens the matching page and shows its active state.
- [x] 1.2 Build the static Overview introduction with links to both workbenches; verify opening Overview makes no request to the backend.

## 2. HTTP workbench

- [x] 2.1 Add the responsive two-pane HTTP layout with method, URL, request headers/body, supported mock response command controls, and a visible generated URL; verify changing each command option updates the generated request URL.
- [ ] 2.2 Serialize command values according to the backend's escaped delimiter rules and send requests with the selected method and request data; verify values containing command delimiters remain intact at the backend.
- [ ] 2.3 Display HTTP status, elapsed time, response headers, response text, and readable failures in collapsible result sections; verify a successful request, a non-success response, and a network failure are distinguishable.

## 3. WebSocket workbench

- [x] 3.1 Add the responsive two-pane WebSocket layout with URL, connect/disconnect controls, command input, and connection state; verify connection actions reflect the browser socket state.
- [ ] 3.2 Send text commands and record outgoing messages, incoming messages, open, close, and error events in collapsible history items; verify messages cannot be sent while disconnected and the existing `/ws` endpoint responds to a command.

## 4. Runtime connectivity and integration

- [ ] 4.1 Configure the Vite development proxy for backend HTTP runtime paths and WebSocket `/ws`; verify requests from the frontend reach the backend without browser cross-origin errors.
- [ ] 4.2 Build the frontend and review the responsive Overview, HTTP, and WebSocket flows together; verify `pnpm --dir front run build` succeeds and the workbenches remain usable at narrow viewport widths.
