FROM node:alpine AS frontend
WORKDIR /src
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml ./
COPY front/package.json ./front/
RUN command -v corepack || npm install --global corepack
RUN corepack enable && pnpm install --frozen-lockfile --ignore-scripts
COPY front/index.html front/tsconfig*.json front/vite.config.ts ./front/
COPY front/src ./front/src
COPY front/public ./front/public
RUN pnpm --dir front run build

FROM rust:alpine AS backend
RUN apk add --no-cache build-base
WORKDIR /src/backend
COPY backend/Cargo.toml backend/Cargo.lock ./
COPY backend/assets ./assets
COPY backend/src ./src
RUN cargo build --locked --release

FROM alpine
WORKDIR /app
RUN mkdir data && chown 1000:1000 data
COPY --from=backend /src/backend/target/release/backend ./yaniko
COPY --from=frontend /src/front/dist ./dist
USER 1000:1000
ENV HOST=0.0.0.0 PORT=5100
EXPOSE 5100
ENTRYPOINT ["/app/yaniko"]
