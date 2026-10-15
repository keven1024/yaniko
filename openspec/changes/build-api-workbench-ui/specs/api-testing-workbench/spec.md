# Spec Delta

## Purpose

The API testing workbench introduces Yaniko and lets users exercise its existing HTTP mock and WebSocket runtime endpoints from a browser interface. It presents request configuration and runtime results in a consistent, navigable workspace.

## ADDED Requirements

### Requirement: Provide Overview and transport navigation
The workbench SHALL provide Overview, HTTP, and WebSocket destinations in its primary navigation, and Overview SHALL introduce the product without requiring a backend request.

#### Scenario: Open Overview
- **WHEN** a user opens the Overview destination
- **THEN** the page presents a concise introduction and links to the HTTP and WebSocket workbenches without making a runtime API request

#### Scenario: Navigate between workbenches
- **WHEN** a user selects HTTP or WebSocket in the primary navigation
- **THEN** the corresponding workbench is displayed and the selected destination is indicated

### Requirement: Configure and send HTTP requests
The HTTP workbench SHALL let users choose an HTTP method, target the existing backend route, configure request headers and body, and configure supported mock response commands.

#### Scenario: Send an HTTP request
- **WHEN** a user provides a target URL and sends a request with a selected method
- **THEN** the browser sends that method to the configured backend URL and displays the resulting response

#### Scenario: Configure a mock response
- **WHEN** a user sets supported command options such as status, response headers, response body, delay, encoding, or stream mode
- **THEN** the workbench represents those options using the existing HTTP command URL format and sends the resulting request to the backend

#### Scenario: Distinguish request and response bodies
- **WHEN** a user configures an HTTP request body or a mock response body
- **THEN** the workbench presents and handles them as separate values, with the mock response body encoded as the backend `body` command

#### Scenario: Display an HTTP response
- **WHEN** the HTTP request completes or fails
- **THEN** the result area displays the status when available, elapsed time, response headers, response body or a readable error, and expandable/collapsible sections for response details

### Requirement: Exercise the WebSocket endpoint
The WebSocket workbench SHALL let users connect to the existing `/ws` endpoint, send text commands or messages, and inspect the resulting connection events and server messages.

#### Scenario: Connect and disconnect
- **WHEN** a user submits a WebSocket URL and chooses Connect or Disconnect
- **THEN** the workbench opens or closes the browser WebSocket connection and displays its current connection state

#### Scenario: Send a WebSocket command
- **WHEN** the connection is open and a user sends a command string
- **THEN** the workbench sends the string over the connection and displays it in the message history

#### Scenario: Inspect WebSocket events
- **WHEN** the connection receives a message or emits an open, close, or error event
- **THEN** the workbench records the event in the result area, where each event's details can be expanded or collapsed

#### Scenario: Send while disconnected
- **WHEN** a user attempts to send while the WebSocket is not open
- **THEN** the workbench does not send the message and communicates that a connection is required
