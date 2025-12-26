# Curebidy - Stack Rust

Migration complète vers un stack 100% Rust avec **Axum** (backend) et **Leptos** (frontend).

## Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                        FRONTEND                                  │
│  ┌─────────────────────────────────────────────────────────┐    │
│  │                    Leptos (WASM)                         │    │
│  │  - Components réactifs                                   │    │
│  │  - Router côté client                                    │    │
│  │  - Tailwind CSS                                          │    │
│  └─────────────────────────────────────────────────────────┘    │
│                            ↓ HTTP                               │
│─────────────────────────────────────────────────────────────────│
│                        BACKEND                                   │
│  ┌─────────────────────────────────────────────────────────┐    │
│  │                    Axum + Tower                          │    │
│  │  - REST API                                              │    │
│  │  - JWT Authentication                                    │    │
│  │  - CORS middleware                                       │    │
│  └─────────────────────────────────────────────────────────┘    │
│                            ↓                                    │
│  ┌─────────────────────────────────────────────────────────┐    │
│  │                    Diesel ORM                            │    │
│  │  - Type-safe queries                                     │    │
│  │  - Migrations                                            │    │
│  │  - Connection pooling (r2d2)                             │    │
│  └─────────────────────────────────────────────────────────┘    │
│                            ↓                                    │
│─────────────────────────────────────────────────────────────────│
│                       DATABASE                                   │
│  ┌──────────────────┐     ┌──────────────────┐                  │
│  │   PostgreSQL     │     │      Redis       │                  │
│  │   (persistent)   │     │     (cache)      │                  │
│  └──────────────────┘     └──────────────────┘                  │
└─────────────────────────────────────────────────────────────────┘
```

## Technologies

### Backend (`rust-backend/`)
- **Axum 0.7** - Framework web async performant
- **Diesel 2.1** - ORM type-safe avec PostgreSQL
- **Tower** - Middleware composable
- **JWT** - Authentification stateless
- **Argon2** - Hachage des mots de passe
- **Serde** - Sérialisation JSON
- **Tokio** - Runtime async

### Frontend (`rust-frontend/`)
- **Leptos 0.6** - Framework réactif compilé en WASM
- **Leptos Router** - Routing côté client
- **Gloo** - Bindings Web APIs
- **Tailwind CSS** - Styling utility-first
- **Trunk** - Build tool pour WASM

## Prérequis

```bash
# Rust toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# WASM target
rustup target add wasm32-unknown-unknown

# Diesel CLI
cargo install diesel_cli --no-default-features --features postgres

# Trunk (build frontend)
cargo install trunk

# cargo-watch (hot reload)
cargo install cargo-watch
```

## Démarrage rapide

### Avec Docker

```bash
# Démarrer tous les services
make dev-rust

# Ou manuellement
docker-compose -f docker-compose.rust.yml up --build
```

### En développement local

```bash
# 1. Démarrer PostgreSQL et Redis
docker-compose -f docker-compose.rust.yml up postgres redis -d

# 2. Configurer les variables d'environnement
cp rust-backend/.env.example rust-backend/.env

# 3. Exécuter les migrations
cd rust-backend && diesel migration run

# 4. Démarrer le backend (terminal 1)
cd rust-backend && cargo watch -x run

# 5. Démarrer le frontend (terminal 2)
cd rust-frontend && trunk serve
```

## Structure du projet

```
rust-backend/
├── Cargo.toml              # Dépendances
├── diesel.toml             # Configuration Diesel
├── migrations/             # Migrations SQL
│   ├── 00000000000000_diesel_initial_setup/
│   ├── 2024_01_01_000001_create_users/
│   ├── 2024_01_01_000002_create_categories_products/
│   ├── 2024_01_01_000003_create_orders/
│   ├── 2024_01_01_000004_create_cart/
│   └── 2024_01_01_000005_create_reviews_cures_blog/
└── src/
    ├── main.rs             # Point d'entrée
    ├── config.rs           # Configuration
    ├── db/
    │   ├── mod.rs          # Connection pool
    │   ├── schema.rs       # Schéma Diesel
    │   └── models.rs       # Modèles
    ├── handlers/
    │   ├── mod.rs
    │   ├── auth.rs         # Authentification
    │   ├── products.rs     # Produits & Catégories
    │   ├── cart.rs         # Panier
    │   ├── orders.rs       # Commandes
    │   └── cures.rs        # Cures bien-être
    ├── middleware/
    │   ├── mod.rs
    │   └── auth.rs         # JWT middleware
    └── errors/
        └── mod.rs          # Gestion des erreurs

rust-frontend/
├── Cargo.toml
├── Trunk.toml              # Configuration Trunk
├── index.html              # Template HTML
├── tailwind.config.js
├── style/
│   └── main.css            # Styles Tailwind
└── src/
    ├── main.rs             # Point d'entrée WASM
    ├── lib.rs              # App component
    ├── api/
    │   ├── mod.rs
    │   ├── client.rs       # Client HTTP
    │   └── types.rs        # Types API
    ├── components/
    │   ├── mod.rs
    │   ├── header.rs
    │   ├── footer.rs
    │   ├── hero.rs
    │   ├── product_card.rs
    │   ├── category_card.rs
    │   ├── cart_item.rs
    │   ├── loading.rs
    │   └── icons.rs
    └── pages/
        ├── mod.rs
        ├── home.rs
        ├── products.rs
        ├── product_detail.rs
        ├── category.rs
        ├── cures.rs
        ├── cure_detail.rs
        ├── cart.rs
        ├── auth.rs
        ├── account.rs
        ├── orders.rs
        └── not_found.rs
```

## API Endpoints

### Authentification
| Méthode | Endpoint | Description |
|---------|----------|-------------|
| POST | `/api/auth/register` | Inscription |
| POST | `/api/auth/login` | Connexion |
| POST | `/api/auth/logout` | Déconnexion |
| GET | `/api/auth/me` | Utilisateur courant |
| GET | `/api/auth/profile` | Profil complet |
| PATCH | `/api/auth/profile` | Mise à jour profil |

### Produits
| Méthode | Endpoint | Description |
|---------|----------|-------------|
| GET | `/api/products` | Liste des produits |
| GET | `/api/products/featured` | Produits populaires |
| GET | `/api/products/:id` | Détail produit |
| GET | `/api/products/slug/:slug` | Produit par slug |

### Catégories
| Méthode | Endpoint | Description |
|---------|----------|-------------|
| GET | `/api/categories` | Liste des catégories |
| GET | `/api/categories/:id` | Détail catégorie |
| GET | `/api/categories/:id/products` | Produits par catégorie |

### Panier (authentifié)
| Méthode | Endpoint | Description |
|---------|----------|-------------|
| GET | `/api/cart` | Voir le panier |
| POST | `/api/cart/items` | Ajouter au panier |
| PATCH | `/api/cart/items/:id` | Modifier quantité |
| DELETE | `/api/cart/items/:id` | Retirer du panier |
| DELETE | `/api/cart` | Vider le panier |

### Commandes (authentifié)
| Méthode | Endpoint | Description |
|---------|----------|-------------|
| GET | `/api/orders` | Mes commandes |
| POST | `/api/orders` | Créer une commande |
| GET | `/api/orders/:id` | Détail commande |
| PATCH | `/api/orders/:id/cancel` | Annuler commande |

### Cures
| Méthode | Endpoint | Description |
|---------|----------|-------------|
| GET | `/api/cures` | Liste des cures |
| GET | `/api/cures/:id` | Détail cure |
| GET | `/api/cures/objectives` | Objectifs disponibles |

## Commandes Make

```bash
# Développement
make dev-rust          # Docker compose up
make backend-dev       # Backend avec hot reload
make frontend-dev      # Frontend avec Trunk

# Base de données
make migrate           # Exécuter migrations
make migrate-redo      # Refaire dernière migration

# Tests & Qualité
make test              # Tous les tests
make fmt               # Formatage
make clippy            # Linter

# Production
make build-rust        # Build Docker images
make up-rust           # Démarrer en production
make down-rust         # Arrêter

# Nettoyage
make clean-rust        # Nettoyer builds
make clean             # Tout nettoyer
```

## Variables d'environnement

```env
# Base de données
DATABASE_URL=postgres://curebidy_user:curebidy_password@localhost:5432/curebidy

# Redis
REDIS_URL=redis://localhost:6379

# JWT
JWT_SECRET=your-super-secret-jwt-key
JWT_EXPIRATION=86400

# Serveur
SERVER_HOST=0.0.0.0
SERVER_PORT=8000

# Stripe
STRIPE_SECRET_KEY=sk_test_xxx
STRIPE_WEBHOOK_SECRET=whsec_xxx

# Frontend
FRONTEND_URL=http://localhost:3000

# Logs
RUST_LOG=curebidy_backend=debug,tower_http=debug
```

## Avantages du stack Rust

1. **Performance** - Compilation native, pas de garbage collector
2. **Sécurité mémoire** - Garanties à la compilation
3. **Type safety** - Erreurs détectées à la compilation
4. **Taille du bundle** - WASM optimisé (~500KB gzippé)
5. **Cohérence** - Même langage frontend/backend
6. **Partage de code** - Types partagés possible

## Migration depuis Django/Next.js

Le stack Rust est une alternative au stack original Django + Next.js. Les deux peuvent coexister:

- `docker-compose.yml` - Stack Django + Next.js
- `docker-compose.rust.yml` - Stack Rust

La base de données PostgreSQL est compatible avec les deux stacks.
