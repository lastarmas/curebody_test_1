.PHONY: help dev dev-rust build build-rust up down logs clean migrate seed

# Default target
help:
	@echo "Curebidy - Commandes disponibles:"
	@echo ""
	@echo "  Stack Rust (Axum + Leptos):"
	@echo "    make dev-rust       - Démarrer en mode développement (Docker)"
	@echo "    make build-rust     - Construire les images Docker Rust"
	@echo "    make up-rust        - Démarrer le stack Rust"
	@echo "    make down-rust      - Arrêter le stack Rust"
	@echo ""
	@echo "  Stack Original (Django + Next.js):"
	@echo "    make dev            - Démarrer en mode développement"
	@echo "    make build          - Construire les images Docker"
	@echo "    make up             - Démarrer les services"
	@echo "    make down           - Arrêter les services"
	@echo ""
	@echo "  Base de données:"
	@echo "    make migrate        - Exécuter les migrations"
	@echo "    make seed           - Insérer les données de test"
	@echo ""
	@echo "  Général:"
	@echo "    make logs           - Voir les logs"
	@echo "    make clean          - Nettoyer les conteneurs et volumes"

# =============================================================================
# STACK RUST (Axum + Leptos)
# =============================================================================

dev-rust:
	docker-compose -f docker-compose.rust.yml up --build

build-rust:
	docker-compose -f docker-compose.rust.yml build

up-rust:
	docker-compose -f docker-compose.rust.yml up -d

down-rust:
	docker-compose -f docker-compose.rust.yml down

logs-rust:
	docker-compose -f docker-compose.rust.yml logs -f

# Backend Rust en local (sans Docker)
backend-dev:
	cd rust-backend && cargo watch -x run

# Frontend Rust en local (sans Docker)
frontend-dev:
	cd rust-frontend && trunk serve

# =============================================================================
# STACK ORIGINAL (Django + Next.js)
# =============================================================================

dev:
	docker-compose up --build

build:
	docker-compose build

up:
	docker-compose up -d

down:
	docker-compose down

logs:
	docker-compose logs -f

# =============================================================================
# BASE DE DONNÉES
# =============================================================================

migrate:
	@echo "Exécution des migrations Diesel..."
	cd rust-backend && diesel migration run

migrate-redo:
	@echo "Refaire la dernière migration..."
	cd rust-backend && diesel migration redo

seed:
	@echo "Insertion des données de test..."
	cd rust-backend && cargo run --bin seed

# =============================================================================
# NETTOYAGE
# =============================================================================

clean:
	docker-compose down -v
	docker-compose -f docker-compose.rust.yml down -v
	docker system prune -f

clean-rust:
	cd rust-backend && cargo clean
	cd rust-frontend && cargo clean
	rm -rf rust-frontend/dist

# =============================================================================
# TESTS
# =============================================================================

test-backend:
	cd rust-backend && cargo test

test-frontend:
	cd rust-frontend && cargo test --target wasm32-unknown-unknown

test: test-backend test-frontend

# =============================================================================
# FORMATAGE & LINT
# =============================================================================

fmt:
	cd rust-backend && cargo fmt
	cd rust-frontend && cargo fmt

clippy:
	cd rust-backend && cargo clippy -- -D warnings
	cd rust-frontend && cargo clippy --target wasm32-unknown-unknown -- -D warnings

lint: fmt clippy
