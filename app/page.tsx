'use client'

import { useState, useEffect } from 'react'
import Link from 'next/link'
import { Button } from '@/components/ui/button'
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { Star, Shield, Truck, Heart, ShoppingCart, ArrowRight } from 'lucide-react'
import { useLanguage } from '@/contexts/LanguageContext'

const getProducts = (t: any) => [
  {
    id: 1,
    nameKey: 'detoxNatural',
    price: 119.99,
    originalPrice: 159.99,
    image: "https://images.pexels.com/photos/4041392/pexels-photo-4041392.jpeg",
    categoryKey: "detox",
    rating: 4.8,
    featured: true
  },
  {
    id: 2,
    nameKey: 'beautyComplex',
    price: 87.50,
    originalPrice: 113.00,
    image: "https://images.pexels.com/photos/4041391/pexels-photo-4041391.jpeg",
    categoryKey: "beauty",
    rating: 4.6,
    featured: true
  },
  {
    id: 3,
    nameKey: 'immuneBoost',
    price: 57.50,
    originalPrice: 73.50,
    image: "https://images.pexels.com/photos/5946080/pexels-photo-5946080.jpeg",
    categoryKey: "immunity",
    rating: 4.9,
    featured: true
  },
  {
    id: 4,
    nameKey: 'serenity',
    price: 51.75,
    originalPrice: 66.75,
    image: "https://images.pexels.com/photos/5946082/pexels-photo-5946082.jpeg",
    categoryKey: "wellness",
    rating: 4.7,
    featured: false
  }
];

const getCategories = (t: any) => [
  { nameKey: "detoxPurification", count: 12, icon: "🍃" },
  { nameKey: "beautyCare", count: 18, icon: "💄" },
  { nameKey: "immunityVitality", count: 15, icon: "🛡️" },
  { nameKey: "weightFitness", count: 9, icon: "⚖️" },
  { nameKey: "mentalWellness", count: 11, icon: "🧠" },
  { nameKey: "naturalCare", count: 14, icon: "🌿" }
];

const getBenefits = (t: any) => [
  {
    icon: <Shield className="h-8 w-8" />,
    title: t.benefits.natural.title,
    description: t.benefits.natural.description
  },
  {
    icon: <Truck className="h-8 w-8" />,
    title: t.benefits.shipping.title,
    description: t.benefits.shipping.description
  },
  {
    icon: <Heart className="h-8 w-8" />,
    title: t.benefits.expertise.title,
    description: t.benefits.expertise.description
  }
];

export default function Home() {
  const [isClient, setIsClient] = useState(false)
  const { t } = useLanguage()

  const products = getProducts(t)
  const categories = getCategories(t)
  const benefits = getBenefits(t)

  useEffect(() => {
    setIsClient(true)
  }, [])

  if (!isClient) {
    return (
      <div className="min-h-screen flex items-center justify-center">
        <div className="text-center">
          <div className="animate-spin rounded-full h-32 w-32 border-b-2 border-emerald-600 mx-auto mb-4"></div>
          <p className="text-lg text-gray-600">{t.common.loading}</p>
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
                {t.hero.badge}
              </Badge>
              <h1 className="text-4xl md:text-6xl font-bold mb-6">
                {t.hero.title}
                <span className="block text-emerald-200">{t.hero.titleHighlight}</span>
              </h1>
              <p className="text-xl mb-8 text-emerald-100">
                {t.hero.subtitle}
              </p>
              <div className="flex flex-col sm:flex-row gap-4">
                <Button size="lg" className="bg-white text-emerald-700 hover:bg-emerald-50">
                  <ShoppingCart className="mr-2 h-4 w-4" />
                  {t.hero.ctaPrimary}
                </Button>
                <Button size="lg" variant="outline" className="border-white text-white hover:bg-white/20">
                  {t.hero.ctaSecondary}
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
            <h2 className="text-3xl font-bold mb-4">{t.products.sectionTitle}</h2>
            <p className="text-gray-600 text-lg">
              {t.products.sectionSubtitle}
            </p>
          </div>

          <div className="grid md:grid-cols-2 lg:grid-cols-4 gap-6">
            {products.map((product) => {
              const productData = t.products[product.nameKey];
              return (
                <Card key={product.id} className="product-card overflow-hidden">
                  <div className="relative">
                    <img
                      src={product.image}
                      alt={productData.name}
                      className="w-full h-48 object-cover"
                    />
                    {product.featured && (
                      <Badge className="absolute top-2 left-2 bg-emerald-500">
                        {t.products.popular}
                      </Badge>
                    )}
                  </div>
                  <CardHeader className="pb-3">
                    <div className="flex justify-between items-start mb-2">
                      <Badge variant="outline" className="text-xs">
                        {t.products[product.categoryKey]}
                      </Badge>
                      <div className="flex items-center text-sm">
                        <Star className="h-4 w-4 text-yellow-400 fill-current" />
                        <span className="ml-1">{product.rating}</span>
                      </div>
                    </div>
                    <CardTitle className="text-lg">{productData.name}</CardTitle>
                    <CardDescription>{productData.description}</CardDescription>
                  </CardHeader>
                  <CardContent className="pb-3">
                    <div className="flex items-center gap-2">
                      <span className="text-2xl font-bold text-emerald-600">
                        ${product.price.toFixed(2)}
                      </span>
                      <span className="text-sm text-gray-500 line-through">
                        ${product.originalPrice.toFixed(2)}
                      </span>
                    </div>
                  </CardContent>
                  <CardFooter>
                    <Button className="w-full bg-emerald-600 hover:bg-emerald-700">
                      <ShoppingCart className="mr-2 h-4 w-4" />
                      {t.products.addToCart}
                    </Button>
                  </CardFooter>
                </Card>
              );
            })}
          </div>
        </div>
      </section>

      {/* Categories */}
      <section className="py-16 bg-gray-50">
        <div className="container mx-auto px-4">
          <div className="text-center mb-12">
            <h2 className="text-3xl font-bold mb-4">{t.categories.sectionTitle}</h2>
            <p className="text-gray-600 text-lg">
              {t.categories.sectionSubtitle}
            </p>
          </div>

          <div className="grid md:grid-cols-2 lg:grid-cols-3 gap-6">
            {categories.map((category, index) => (
              <div key={index}>
                <Card className="p-6 text-center hover:shadow-lg transition-shadow cursor-pointer">
                  <div className="text-4xl mb-4">{category.icon}</div>
                  <h3 className="text-xl font-semibold mb-2">{t.categories[category.nameKey]}</h3>
                  <p className="text-gray-600">{category.count} {t.categories.productsCount}</p>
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
            {t.cta.title}
          </h2>
          <p className="text-xl mb-8 text-emerald-100">
            {t.cta.subtitle}
          </p>
          <div className="flex flex-col sm:flex-row gap-4 justify-center">
            <Button size="lg" variant="secondary" className="bg-white text-emerald-700">
              {t.cta.primaryButton}
            </Button>
            <Button size="lg" variant="outline" className="border-white text-white hover:bg-white/20">
              {t.cta.secondaryButton}
            </Button>
          </div>
        </div>
      </section>
    </div>
  );
}
