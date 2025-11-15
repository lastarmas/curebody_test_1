// i18n configuration for Canadian market (EN/FR)
export type Locale = 'en' | 'fr';

export const defaultLocale: Locale = 'en';
export const locales: Locale[] = ['en', 'fr'];

export const translations = {
  en: {
    // Navigation
    nav: {
      home: 'Home',
      products: 'Products',
      about: 'About',
      contact: 'Contact',
      cart: 'Cart',
      account: 'Account',
    },
    // Hero Section
    hero: {
      badge: '🌿 New 2024',
      title: 'Your Health,',
      titleHighlight: 'Our Priority',
      subtitle: 'Discover our wellness cures and carefully selected natural products for your health and beauty.',
      ctaPrimary: 'Discover our products',
      ctaSecondary: 'Learn more',
    },
    // Benefits
    benefits: {
      natural: {
        title: '100% Natural',
        description: 'Certified organic and natural products',
      },
      shipping: {
        title: 'Fast Delivery',
        description: 'Shipping within 24h across Canada',
      },
      expertise: {
        title: 'Medical Expertise',
        description: 'Formulated by healthcare professionals',
      },
    },
    // Products
    products: {
      sectionTitle: 'Our Featured Products',
      sectionSubtitle: 'Discover our best wellness cures and products',
      popular: 'Popular',
      addToCart: 'Add to cart',
      // Product categories
      detox: 'Detox',
      beauty: 'Beauty',
      immunity: 'Immunity',
      wellness: 'Wellness',
      // Specific products
      detoxNatural: {
        name: 'Natural Detox Cure',
        description: '21-day purification program to eliminate toxins',
      },
      beautyComplex: {
        name: 'Radiant Beauty Complex',
        description: 'Complete care for radiant and hydrated skin',
      },
      immuneBoost: {
        name: 'Premium Immune Boost',
        description: 'Strengthen your natural defenses with organic ingredients',
      },
      serenity: {
        name: 'Serenity & Sleep',
        description: 'Helps reduce stress and improve sleep quality',
      },
    },
    // Categories
    categories: {
      sectionTitle: 'Our Categories',
      sectionSubtitle: 'Explore our different product ranges',
      detoxPurification: 'Detox & Purification',
      beautyCare: 'Beauty & Care',
      immunityVitality: 'Immunity & Vitality',
      weightFitness: 'Weight & Fitness',
      mentalWellness: 'Mental Wellness',
      naturalCare: 'Natural Care',
      productsCount: 'products',
    },
    // CTA Section
    cta: {
      title: 'Ready to Start Your Cure?',
      subtitle: 'Join thousands of satisfied customers and transform your wellness',
      primaryButton: 'Start now',
      secondaryButton: 'Contact us',
    },
    // Common
    common: {
      loading: 'Loading Curebidy...',
      currency: 'CAD',
      currencySymbol: '$',
    },
  },
  fr: {
    // Navigation
    nav: {
      home: 'Accueil',
      products: 'Produits',
      about: 'À propos',
      contact: 'Contact',
      cart: 'Panier',
      account: 'Compte',
    },
    // Hero Section
    hero: {
      badge: '🌿 Nouveauté 2024',
      title: 'Votre Santé,',
      titleHighlight: 'Notre Priorité',
      subtitle: 'Découvrez nos cures bien-être et produits naturels soigneusement sélectionnés pour votre santé et votre beauté.',
      ctaPrimary: 'Découvrir nos produits',
      ctaSecondary: 'En savoir plus',
    },
    // Benefits
    benefits: {
      natural: {
        title: '100% Naturel',
        description: 'Produits certifiés bio et naturels',
      },
      shipping: {
        title: 'Livraison Rapide',
        description: 'Expédition sous 24h partout au Canada',
      },
      expertise: {
        title: 'Expertise Médicale',
        description: 'Formulés par des professionnels de santé',
      },
    },
    // Products
    products: {
      sectionTitle: 'Nos Produits Phares',
      sectionSubtitle: 'Découvrez nos meilleures cures et produits bien-être',
      popular: 'Populaire',
      addToCart: 'Ajouter au panier',
      // Product categories
      detox: 'Détox',
      beauty: 'Beauté',
      immunity: 'Immunité',
      wellness: 'Bien-être',
      // Specific products
      detoxNatural: {
        name: 'Cure Détox Naturelle',
        description: 'Programme de purification de 21 jours pour éliminer les toxines',
      },
      beautyComplex: {
        name: 'Complexe Beauté Éclat',
        description: 'Soin complet pour une peau radieuse et hydratée',
      },
      immuneBoost: {
        name: 'Boost Immunitaire Premium',
        description: 'Renforce vos défenses naturelles avec des ingrédients bio',
      },
      serenity: {
        name: 'Sérénité & Sommeil',
        description: 'Aide à réduire le stress et améliorer la qualité du sommeil',
      },
    },
    // Categories
    categories: {
      sectionTitle: 'Nos Catégories',
      sectionSubtitle: 'Explorez nos différentes gammes de produits',
      detoxPurification: 'Détox & Purification',
      beautyCare: 'Beauté & Soins',
      immunityVitality: 'Immunité & Vitalité',
      weightFitness: 'Minceur & Forme',
      mentalWellness: 'Bien-être Mental',
      naturalCare: 'Soins Naturels',
      productsCount: 'produits',
    },
    // CTA Section
    cta: {
      title: 'Prêt à Commencer Votre Cure ?',
      subtitle: 'Rejoignez des milliers de clients satisfaits et transformez votre bien-être',
      primaryButton: 'Commencer maintenant',
      secondaryButton: 'Contactez-nous',
    },
    // Common
    common: {
      loading: 'Chargement de Curebidy...',
      currency: 'CAD',
      currencySymbol: '$',
    },
  },
};

export function getTranslation(locale: Locale) {
  return translations[locale] || translations[defaultLocale];
}
