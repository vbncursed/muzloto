FROM node:26.15.1-trixie-slim AS webbuild

RUN npm install --global corepack@0.37.0 \
    && install -d -o node -g node /app

WORKDIR /app
USER node
COPY --chown=node:node package.json yarn.lock .yarnrc.yml ./
RUN corepack yarn install --immutable

COPY --chown=node:node index.html tsconfig.json vite.config.ts ./
COPY --chown=node:node public/ ./public/
COPY --chown=node:node src/ ./src/
RUN corepack yarn build

FROM caddy:2-alpine AS production
COPY --from=webbuild /app/dist/ /srv/
COPY Caddyfile /etc/caddy/Caddyfile

FROM webbuild AS preview
CMD ["corepack", "yarn", "preview", "--port", "5173", "--host", "0.0.0.0", "--strictPort"]
