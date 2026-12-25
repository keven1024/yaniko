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
RUN mkdir data && chown 10001:10001 data
COPY --from=backend /src/backend/target/release/backend ./yaniko
COPY --from=frontend /src/front/dist ./dist
ENV HOST=0.0.0.0 URL=http://localhost:5101 DATABASE__URL=sqlite:///app/data/data.db?mode=rwc
USER 10001:10001
EXPOSE 5101
ENTRYPOINT ["/app/yaniko"]
