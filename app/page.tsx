'use client'

import { useState, useEffect } from 'react'
import Link from 'next/link'
import { Button } from '@/components/ui/button'
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { Star, Shield, Truck, Heart, ShoppingCart, ArrowRight } from 'lucide-react'

const featuredProducts = [
  {
    id: 1,
    name: "Cure Détox Naturelle",
    description: "Programme de purification de 21 jours pour éliminer les toxines",
    price: 89.99,
    originalPrice: 119.99,
    image: "https://images.pexels.com/photos/4041392/pexels-photo-4041392.jpeg",
    category: "Détox",
    rating: 4.8,
    featured: true
  },
  {
    id: 2,
    name: "Complexe Beauté Éclat",
    description: "Soin complet pour une peau radieuse et hydratée",
    price: 65.50,
    originalPrice: 85.00,
    image: "https://images.pexels.com/photos/4041391/pexels-photo-4041391.jpeg",
    category: "Beauté",
    rating: 4.6,
    featured: true
  },
  {
    id: 3,
    name: "Boost Immunitaire Premium",
    description: "Renforce vos défenses naturelles avec des ingrédients bio",
    price: 42.99,
    originalPrice: 55.00,
    image: "https://images.pexels.com/photos/5946080/pexels-photo-5946080.jpeg",
    category: "Immunité",
    rating: 4.9,
    featured: true
  },
  {
    id: 4,
    name: "Sérénité & Sommeil",
    description: "Aide à réduire le stress et améliorer la qualité du sommeil",
    price: 38.75,
    originalPrice: 49.99,
    image: "https://images.pexels.com/photos/5946082/pexels-photo-5946082.jpeg",
    category: "Bien-être",
    rating: 4.7,
    featured: false
  }
];

const categories = [
  { name: "Détox & Purification", count: 12, icon: "🍃" },
  { name: "Beauté & Soins", count: 18, icon: "💄" },
  { name: "Immunité & Vitalité", count: 15, icon: "🛡️" },
  { name: "Minceur & Forme", count: 9, icon: "⚖️" },
  { name: "Bien-être Mental", count: 11, icon: "🧠" },
  { name: "Soins Naturels", count: 14, icon: "🌿" }
];

const benefits = [
  {
    icon: <Shield className="h-8 w-8" />,
    title: "100% Naturel",
    description: "Produits certifiés bio et naturels"
  },
  {
    icon: <Truck className="h-8 w-8" />,
    title: "Livraison Rapide",
    description: "Expédition sous 24h en France"
  },
  {
    icon: <Heart className="h-8 w-8" />,
    title: "Expertise Médicale",
    description: "Formulés par des professionnels de santé"
  }
];

export default function Home() {
  const [isClient, setIsClient] = useState(false)

  useEffect(() => {
    setIsClient(true)
  }, [])

  if (!isClient) {
    return (
      <div className="min-h-screen flex items-center justify-center">
        <div className="text-center">
          <div className="animate-spin rounded-full h-32 w-32 border-b-2 border-emerald-600 mx-auto mb-4"></div>
          <p className="text-lg text-gray-600">Chargement de Curebidy...</p>
        </div>
      </div>
    )
  }

  return (
    <div className="min-h-screen">
      {/* Hero Section */}
      <section className="hero-gradient text-white py-20">
        <div className="container mx-auto px-4">
          <div className="grid md:grid-cols-2 gap-12 items-center">
            <div>
              <Badge variant="secondary" className="mb-4 bg-white/20 text-white border-none">
                🌿 Nouveauté 2024
              </Badge>
              <h1 className="text-4xl md:text-6xl font-bold mb-6">
                Votre Santé,
                <span className="block text-emerald-200">Notre Priorité</span>
              </h1>
              <p className="text-xl mb-8 text-emerald-100">
                Découvrez nos cures bien-être et produits naturels soigneusement sélectionnés 
                pour votre santé et votre beauté.
              </p>
              <div className="flex flex-col sm:flex-row gap-4">
                <Button size="lg" className="bg-white text-emerald-700 hover:bg-emerald-50">
                  <ShoppingCart className="mr-2 h-4 w-4" />
                  Découvrir nos produits
                </Button>
                <Button size="lg" variant="outline" className="border-white text-white hover:bg-white/20">
                  En savoir plus
                  <ArrowRight className="ml-2 h-4 w-4" />
                </Button>
              </div>
            </div>
            <div className="relative">
              <div className="animate-float">
                <img 
                  src="https://images.pexels.com/photos/4041392/pexels-photo-4041392.jpeg" 
                  alt="Produits bien-être" 
                  className="rounded-2xl shadow-2xl w-full h-64 md:h-96 object-cover"
                />
              </div>
            </div>
          </div>
        </div>
      </section>

      {/* Benefits Section */}
      <section className="py-16 bg-gray-50">
        <div className="container mx-auto px-4">
          <div className="grid md:grid-cols-3 gap-8">
            {benefits.map((benefit, index) => (
              <div key={index} className="text-center">
                <div className="bg-emerald-100 w-16 h-16 rounded-full flex items-center justify-center mx-auto mb-4">
                  {benefit.icon}
                </div>
                <h3 className="text-xl font-semibold mb-2">{benefit.title}</h3>
                <p className="text-gray-600">{benefit.description}</p>
              </div>
            ))}
          </div>
        </div>
      </section>

      {/* Featured Products */}
      <section className="py-16">
        <div className="container mx-auto px-4">
          <div className="text-center mb-12">
            <h2 className="text-3xl font-bold mb-4">Nos Produits Phares</h2>
            <p className="text-gray-600 text-lg">
              Découvrez nos meilleures cures et produits bien-être
            </p>
          </div>
          
          <div className="grid md:grid-cols-2 lg:grid-cols-4 gap-6">
            {featuredProducts.map((product) => (
              <Card key={product.id} className="product-card overflow-hidden">
                <div className="relative">
                  <img 
                    src={product.image} 
                    alt={product.name}
                    className="w-full h-48 object-cover"
                  />
                  {product.featured && (
                    <Badge className="absolute top-2 left-2 bg-emerald-500">
                      Populaire
                    </Badge>
                  )}
                </div>
                <CardHeader className="pb-3">
                  <div className="flex justify-between items-start mb-2">
                    <Badge variant="outline" className="text-xs">
                      {product.category}
                    </Badge>
                    <div className="flex items-center text-sm">
                      <Star className="h-4 w-4 text-yellow-400 fill-current" />
                      <span className="ml-1">{product.rating}</span>
                    </div>
                  </div>
                  <CardTitle className="text-lg">{product.name}</CardTitle>
                  <CardDescription>{product.description}</CardDescription>
                </CardHeader>
                <CardContent className="pb-3">
                  <div className="flex items-center gap-2">
                    <span className="text-2xl font-bold text-emerald-600">
                      {product.price.toFixed(2)}€
                    </span>
                    <span className="text-sm text-gray-500 line-through">
                      {product.originalPrice.toFixed(2)}€
                    </span>
                  </div>
                </CardContent>
                <CardFooter>
                  <Button className="w-full bg-emerald-600 hover:bg-emerald-700">
                    <ShoppingCart className="mr-2 h-4 w-4" />
                    Ajouter au panier
                  </Button>
                </CardFooter>
              </Card>
            ))}
          </div>
        </div>
      </section>

      {/* Categories */}
      <section className="py-16 bg-gray-50">
        <div className="container mx-auto px-4">
          <div className="text-center mb-12">
            <h2 className="text-3xl font-bold mb-4">Nos Catégories</h2>
            <p className="text-gray-600 text-lg">
              Explorez nos différentes gammes de produits
            </p>
          </div>
          
          <div className="grid md:grid-cols-2 lg:grid-cols-3 gap-6">
            {categories.map((category, index) => (
              <div key={index}>
                <Card className="p-6 text-center hover:shadow-lg transition-shadow cursor-pointer">
                  <div className="text-4xl mb-4">{category.icon}</div>
                  <h3 className="text-xl font-semibold mb-2">{category.name}</h3>
                  <p className="text-gray-600">{category.count} produits</p>
                </Card>
              </div>
            ))}
          </div>
        </div>
      </section>

      {/* CTA Section */}
      <section className="py-16 bg-emerald-600 text-white">
        <div className="container mx-auto px-4 text-center">
          <h2 className="text-3xl font-bold mb-4">
            Prêt à Commencer Votre Cure ?
          </h2>
          <p className="text-xl mb-8 text-emerald-100">
            Rejoignez des milliers de clients satisfaits et transformez votre bien-être
          </p>
          <div className="flex flex-col sm:flex-row gap-4 justify-center">
            <Button size="lg" variant="secondary" className="bg-white text-emerald-700">
              Commencer maintenant
            </Button>
            <Button size="lg" variant="outline" className="border-white text-white hover:bg-white/20">
              Contactez-nous
            </Button>
          </div>
        </div>
      </section>
    </div>
  );
}
