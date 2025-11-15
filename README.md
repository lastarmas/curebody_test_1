# 🇨🇦 Curebidy Canada - Plateforme E-commerce Bien-être / Wellness E-commerce Platform

Application e-commerce complète dédiée aux cures minceur, beauté et bien-être, optimisée pour le marché canadien avec support bilingue (EN/FR).

Complete e-commerce platform for wellness, beauty and health products, optimized for the Canadian market with bilingual support (EN/FR).

## 🚀 Architecture

- **Backend**: Django 5 + Django REST Framework
- **Frontend**: React 18 + Next.js 14 + Tailwind CSS
- **Base de données / Database**: PostgreSQL
- **Authentification / Auth**: JWT
- **Paiements / Payments**: Stripe (CAD)
- **Déploiement / Deployment**: Docker Compose, Vercel
- **Internationalisation / i18n**: Anglais / Français (EN/FR)
- **Devise / Currency**: Dollars Canadiens (CAD)

## 📁 Structure du projet

```
curebidy/
├── backend/                 # Django API
├── frontend/               # React/Next.js App
├── docker-compose.yml      # Configuration Docker
├── .env.example           # Variables d'environnement
└── README.md
```

## 🛠 Installation et déploiement local

### Prérequis
- Docker et Docker Compose
- Python 3.11+
- Node.js 18+

### 1. Cloner le projet
```bash
git clone <repository-url>
cd curebidy
```

### 2. Configuration de l'environnement
```bash
cp .env.example .env
# Éditer .env avec vos configurations
```

### 3. Démarrage avec Docker (Recommandé)
```bash
docker-compose up -d
```

### 4. Démarrage manuel

#### Backend Django
```bash
cd backend
python -m venv venv
source venv/bin/activate  # Linux/Mac
# ou venv\Scripts\activate  # Windows
pip install -r requirements.txt
python manage.py migrate
python manage.py createsuperuser
python manage.py runserver
```

#### Frontend React
```bash
cd frontend
npm install
npm run dev
```

## 🌐 Accès aux applications

- **Frontend**: http://localhost:3000
- **Backend API**: http://localhost:8000
- **Admin Django**: http://localhost:8000/admin

## 📊 Modules implémentés / Implemented Modules

- ✅ Utilisateurs et authentification / Users & authentication
- ✅ Catalogue produits avec catégories / Product catalog with categories
- ✅ Panier et commandes / Cart & orders
- ✅ Paiements Stripe (CAD) / Stripe payments (CAD)
- ✅ Programmes de cures personnalisés / Personalized wellness programs
- ✅ Articles et conseils / Articles & tips
- ✅ Avis clients / Customer reviews
- ✅ Dashboard admin / Admin dashboard
- ✅ Recherche et filtres / Search & filters
- ✅ **Support bilingue EN/FR** / **Bilingual support EN/FR**
- ✅ **Taxes canadiennes (GST/HST/PST)** / **Canadian taxes**
- ✅ **Optimisé pour le Canada** / **Optimized for Canada**

## 🔧 Configuration Stripe

1. Créer un compte Stripe
2. Récupérer les clés API dans le dashboard Stripe
3. Ajouter dans `.env`:
```
STRIPE_PUBLISHABLE_KEY=pk_test_...
STRIPE_SECRET_KEY=sk_test_...
STRIPE_WEBHOOK_SECRET=whsec_...
```

## 🐛 Dépannage

### Problèmes courants

1. **Ports déjà utilisés**: Modifier les ports dans docker-compose.yml
2. **Variables d'environnement manquantes**: Vérifier le fichier .env
3. **Base de données**: Redémarrer les containers Docker

### Commandes utiles

```bash
# Voir les logs
docker-compose logs -f

# Redémarrer les services
docker-compose restart

# Arrêter tous les services
docker-compose down

# Reconstruire les images
docker-compose build --no-cache
```

## 🇨🇦 Déploiement pour le Canada / Canadian Deployment

**📖 Guide complet de déploiement / Complete deployment guide:**
Consultez `DEPLOYMENT_CANADA.md` pour des instructions détaillées.
See `DEPLOYMENT_CANADA.md` for detailed instructions.

### Quick Start:

1. **Configuration:**
   ```bash
   cp .env.canada .env
   # Éditez .env avec vos clés Stripe Canada / Edit .env with your Stripe Canada keys
   ```

2. **Installation:**
   ```bash
   npm install
   npm run build
   npm start
   ```

3. **Docker (Production):**
   ```bash
   docker-compose -f docker-compose.prod.yml up -d
   ```

## 🌍 Support Bilingue / Bilingual Support

L'application supporte automatiquement:
The application automatically supports:

- 🇬🇧 **Anglais / English**
- 🇫🇷 **Français / French**

Les utilisateurs peuvent changer de langue via le sélecteur dans le header.
Users can switch languages using the selector in the header.

## 💳 Paiements Canadiens / Canadian Payments

- ✅ Stripe configuré pour CAD / Stripe configured for CAD
- ✅ Taxes canadiennes (GST/HST/PST) / Canadian taxes
- ✅ Devise: $ CAD / Currency: $ CAD

## 📞 Support

**Email:** support@curebidy.ca
**Phone:** 1-800-WELLNESS

Pour toute question ou problème, consulter `DEPLOYMENT_CANADA.md` ou créer une issue.
For any questions or issues, see `DEPLOYMENT_CANADA.md` or create an issue.
