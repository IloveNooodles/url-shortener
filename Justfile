mod backend 'backend'
mod frontend 'frontend'

build-docker-backend:
  docker build -f Dockerfile.backend -t url-shortener-backend:latest .

build-docker-frontend:
  docker build -f Dockerfile.frontend -t url-shortener-frontend:latest .

