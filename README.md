# Curebidy - Plateforme E-commerce Bien-être

Application e-commerce complète dédiée aux cures minceur, beauté et bien-être.

## 🚀 Architecture

- **Backend**: Django 5 + Django REST Framework
- **Frontend**: React 18 + Next.js 14 + Tailwind CSS
- **Base de données**: PostgreSQL
- **Authentification**: JWT
- **Paiements**: Stripe
- **Déploiement**: Docker Compose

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

## 📊 Modules implémentés

- ✅ Utilisateurs et authentification
- ✅ Catalogue produits avec catégories
- ✅ Panier et commandes
- ✅ Paiements Stripe
- ✅ Programmes de cures personnalisés
- ✅ Articles et conseils
- ✅ Avis clients
- ✅ Dashboard admin
- ✅ Recherche et filtres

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

## 📞 Support

Pour toute question ou problème, consulter la documentation ou créer une issue.
