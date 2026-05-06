FROM oven/bun:1.3 AS deps
WORKDIR /app

# Install Java for openapi-generator-cli
# RUN apk add --no-cache openjdk21-jre

# Copy workspace configuration and lockfile
COPY frontend/package.json frontend/bun.lock ./
COPY frontend/apps/user-portal/package.json ./apps/user-portal/package.json
COPY frontend/packages/ui/package.json ./packages/ui/package.json

RUN bun ci

COPY frontend . 
COPY frontend/docs/openapi.yaml docs/openapi.yaml

RUN bun x openapi-generator-cli generate -i docs/openapi.yaml -g typescript-axios -o src/api/generated --skip-validate-spec --additional-properties=npmName=api,npmVersion=0.0.1,supportsES6=true,withSeparateModelsAndApi=true,apiPackage=api,modelPackage=model,enumPropertyNaming=original

RUN bun run build

FROM nginx:alpine AS release

# Remove default Nginx config
RUN rm /etc/nginx/conf.d/default.conf

# Copy custom nginx config
COPY frontend/config/nginx.conf /etc/nginx/nginx.conf
COPY frontend/config/nonce.js /etc/nginx/nonce.js
COPY --from=deps /app/apps/user-portal/dist /usr/share/nginx/html

# Expose HTTP port
EXPOSE 80

CMD ["nginx", "-g", "daemon off;"]
