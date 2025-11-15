# Curebidy Canada - Guide de Déploiement / Deployment Guide

## 🇨🇦 Configuration pour le Marché Canadien / Canadian Market Configuration

Cette application a été optimisée pour le marché canadien avec support bilingue (Anglais/Français).
This application has been optimized for the Canadian market with bilingual support (English/French).

---

## 📋 Table des Matières / Table of Contents

1. [Prérequis / Prerequisites](#prerequisites)
2. [Configuration de l'Environnement / Environment Setup](#environment-setup)
3. [Paiements Stripe (Canada) / Stripe Payments (Canada)](#stripe-configuration)
4. [Taxes Canadiennes / Canadian Taxes](#canadian-taxes)
5. [Déploiement / Deployment](#deployment)
6. [Optimisations / Optimizations](#optimizations)

---

## 🔧 Prérequis / Prerequisites

### Technologies Requises / Required Technologies:
- **Node.js**: v18 ou supérieur / v18 or higher
- **npm**: v9 ou supérieur / v9 or higher
- **PostgreSQL**: v14 ou supérieur / v14 or higher
- **Redis** (optionnel / optional): pour le caching / for caching

### Comptes Nécessaires / Required Accounts:
- ✅ Compte Stripe Canada / Stripe Canada account
- ✅ Domaine canadien (.ca recommandé) / Canadian domain (.ca recommended)
- ✅ Service d'hébergement / Hosting service (Vercel, AWS, DigitalOcean, etc.)
- ✅ Compte Google Analytics (optionnel) / Google Analytics account (optional)

---

## ⚙️ Configuration de l'Environnement / Environment Setup

### 1. Variables d'Environnement / Environment Variables

Copiez le fichier `.env.canada` et renommez-le en `.env`:
Copy the `.env.canada` file and rename it to `.env`:

\`\`\`bash
cp .env.canada .env
\`\`\`

### 2. Configuration des Variables / Variables Configuration

Éditez le fichier `.env` avec vos informations:
Edit the `.env` file with your information:

\`\`\`env
# Application
NEXT_PUBLIC_APP_URL=https://votre-domaine.ca
NEXT_PUBLIC_API_URL=https://api.votre-domaine.ca

# Stripe Canada
NEXT_PUBLIC_STRIPE_PUBLISHABLE_KEY=pk_live_votre_cle_publique
STRIPE_SECRET_KEY=sk_live_votre_cle_secrete
STRIPE_WEBHOOK_SECRET=whsec_votre_secret_webhook

# Base de données / Database
DATABASE_URL=postgresql://user:password@host:5432/curebidy

# Taxes Canadiennes / Canadian Taxes
TAX_REGISTRATION_NUMBER=votre_numero_GST_HST
\`\`\`

---

## 💳 Configuration Stripe (Canada) / Stripe Configuration (Canada)

### Étape 1: Créer un Compte Stripe Canada / Step 1: Create Stripe Canada Account

1. Allez sur / Go to: https://stripe.com/ca
2. Créez un compte avec adresse canadienne / Create account with Canadian address
3. Configurez pour accepter CAD / Configure to accept CAD

### Étape 2: Configurer les Clés API / Step 2: Configure API Keys

Dans votre tableau de bord Stripe / In your Stripe dashboard:
1. Allez dans **Développeurs > Clés API** / Go to **Developers > API Keys**
2. Copiez la clé publique (pk_live_...) / Copy publishable key (pk_live_...)
3. Copiez la clé secrète (sk_live_...) / Copy secret key (sk_live_...)

### Étape 3: Webhooks

1. Créez un endpoint webhook: `https://votre-domaine.ca/api/webhooks/stripe`
2. Sélectionnez les événements / Select events:
   - `payment_intent.succeeded`
   - `payment_intent.payment_failed`
   - `customer.created`
   - `customer.updated`
3. Copiez le secret du webhook / Copy webhook secret

### Devise / Currency
✅ Configuré pour CAD (Dollars Canadiens) / Configured for CAD (Canadian Dollars)
✅ Symbole: $ / Symbol: $

---

## 🏛️ Taxes Canadiennes / Canadian Taxes

### GST/HST Configuration

L'application supporte les taxes canadiennes suivantes:
The application supports the following Canadian taxes:

| Province | Type de Taxe / Tax Type | Taux / Rate |
|----------|-------------------------|-------------|
| Ontario (ON) | HST | 13% |
| Québec (QC) | GST + QST | 5% + 9.975% |
| Colombie-Britannique (BC) | GST + PST | 5% + 7% |
| Alberta (AB) | GST seulement / only | 5% |
| Autres provinces / Other provinces | Varie / Varies | - |

### Numéro d'Enregistrement / Registration Number

Obtenez votre numéro GST/HST:
Get your GST/HST number:
1. https://www.canada.ca/fr/agence-revenu/services/impot/entreprises/sujets/tps-tvh-entreprises.html
2. Ajoutez-le dans `.env`: `TAX_REGISTRATION_NUMBER=123456789RT0001`

---

## 🚀 Déploiement / Deployment

### Option 1: Vercel (Recommandé / Recommended)

1. **Installation / Install Vercel CLI:**
   \`\`\`bash
   npm i -g vercel
   \`\`\`

2. **Connexion / Login:**
   \`\`\`bash
   vercel login
   \`\`\`

3. **Déploiement / Deploy:**
   \`\`\`bash
   vercel --prod
   \`\`\`

4. **Configurer les variables d'environnement / Configure environment variables:**
   - Allez dans le projet Vercel / Go to Vercel project
   - Settings > Environment Variables
   - Ajoutez toutes les variables de `.env` / Add all variables from `.env`

### Option 2: Docker (Pour serveurs / For servers)

1. **Build l'image / Build image:**
   \`\`\`bash
   docker build -t curebidy-canada .
   \`\`\`

2. **Lancer le conteneur / Run container:**
   \`\`\`bash
   docker run -p 3000:3000 --env-file .env curebidy-canada
   \`\`\`

### Option 3: Build Manuel / Manual Build

1. **Installation des dépendances / Install dependencies:**
   \`\`\`bash
   npm install
   \`\`\`

2. **Build de production / Production build:**
   \`\`\`bash
   npm run build
   \`\`\`

3. **Démarrage / Start:**
   \`\`\`bash
   npm start
   \`\`\`

---

## 🎯 Optimisations / Optimizations

### Performance

✅ **Images optimisées** / Optimized images (WebP, AVIF)
✅ **Code splitting automatique** / Automatic code splitting
✅ **Compression Gzip/Brotli**
✅ **Caching agressif** / Aggressive caching
✅ **CDN ready**

### SEO pour le Canada / SEO for Canada

✅ **Meta tags bilingues** / Bilingual meta tags
✅ **Sitemap XML**
✅ **robots.txt configuré** / configured
✅ **Structured data (Schema.org)**
✅ **Open Graph pour réseaux sociaux** / for social media

### Sécurité / Security

✅ **HTTPS obligatoire** / required
✅ **Headers de sécurité** / Security headers
✅ **Protection CSRF**
✅ **Validation des entrées** / Input validation
✅ **Rate limiting**

---

## 📊 Suivi et Analytics / Tracking and Analytics

### Google Analytics

1. Créez une propriété GA4 / Create GA4 property
2. Ajoutez le Measurement ID dans `.env`:
   \`\`\`env
   NEXT_PUBLIC_GA_MEASUREMENT_ID=G-XXXXXXXXXX
   \`\`\`

### Stripe Dashboard

Surveillez vos paiements et revenus:
Monitor your payments and revenue:
- https://dashboard.stripe.com

---

## 🌐 Domaine et DNS / Domain and DNS

### Configuration DNS Recommandée / Recommended DNS Configuration

\`\`\`
Type    Name    Value
A       @       IP_de_votre_serveur
CNAME   www     votre-domaine.ca
CNAME   api     api.votre-domaine.ca
\`\`\`

### Certificat SSL

Utilisez Let's Encrypt (gratuit) ou votre fournisseur d'hébergement:
Use Let's Encrypt (free) or your hosting provider:
\`\`\`bash
certbot --nginx -d votre-domaine.ca -d www.votre-domaine.ca
\`\`\`

---

## 🧪 Tests Avant Production / Pre-Production Tests

### Checklist:

- [ ] Tests de paiement avec Stripe test mode
- [ ] Vérification du calcul des taxes
- [ ] Test du changement de langue EN/FR
- [ ] Test de responsive design
- [ ] Test de performance (Lighthouse)
- [ ] Vérification des emails transactionnels
- [ ] Test des webhooks Stripe
- [ ] Vérification SSL/HTTPS
- [ ] Test de formulaires (validation)
- [ ] Test du panier d'achat

---

## 📱 Support Client / Customer Support

### Informations de Contact / Contact Information

- **Email**: support@curebidy.ca
- **Téléphone / Phone**: 1-800-WELLNESS
- **Adresse / Address**: Toronto, ON, Canada

### Langues Supportées / Supported Languages
- 🇬🇧 English
- 🇫🇷 Français

---

## 🔄 Mises à Jour / Updates

Pour mettre à jour l'application / To update the application:

\`\`\`bash
git pull origin main
npm install
npm run build
pm2 restart curebidy  # si vous utilisez PM2 / if using PM2
\`\`\`

---

## 📞 Besoin d'Aide? / Need Help?

Pour toute question ou problème:
For any questions or issues:

1. Consultez la documentation / Check documentation: `/README.md`
2. Vérifiez les logs / Check logs: `npm run logs`
3. Contactez le support technique / Contact tech support

---

## 🎉 Application Prête pour le Marché Canadien! / Ready for Canadian Market!

Votre application Curebidy est maintenant:
Your Curebidy application is now:

✅ **Bilingue** (EN/FR) / Bilingual
✅ **Optimisée pour le Canada** / Optimized for Canada
✅ **Intégration Stripe CAD** / Stripe CAD integration
✅ **Taxes canadiennes configurées** / Canadian taxes configured
✅ **SEO optimisé** / SEO optimized
✅ **Prête pour la production** / Production ready

**Bonne chance avec votre lancement! / Good luck with your launch!** 🚀🇨🇦
