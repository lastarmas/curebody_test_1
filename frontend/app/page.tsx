'use client'

import { useState, useEffect } from 'react'
import { Heart, Star, Truck, Shield, Leaf } from 'lucide-react'

export default function Home() {
  const [featuredProducts, setFeaturedProducts] = useState([])

  useEffect(() => {
    // Simuler le chargement des produits vedettes
    setFeaturedProducts([
      {
        id: 1,
        name: "Cure Détox 15 jours",
        price: 89.90,
        image: "https://images.unsplash.com/photo-1546069901-ba9599a7e63c?w=400&h=300&fit=crop",
        rating: 4.8
      },
      {
        id: 2,
        name: "Programme Minceur 30 jours",
        price: 149.90,
        image: "https://images.unsplash.com/photo-1490645935967-10de6ba17061?w=400&h=300&fit=crop",
        rating: 4.9
      },
      {
        id: 3,
        name: "Complexe Beauté Peau",
        price: 59.90,
        image: "https://images.unsplash.com/photo-1556228578-8c89e6adf883?w=400&h=300&fit=crop",
        rating: 4.7
      }
    ])
  }, [])

  return (
    <div className="min-h-screen bg-gradient-to-br from-green-50 to-blue-50">
      {/* Hero Section */}
      <section className="relative bg-gradient-to-r from-primary-600 to-secondary-600 text-white">
        <div className="container mx-auto px-4 py-24">
          <div className="max-w-2xl">
            <h1 className="text-5xl font-bold mb-6">
              Votre bien-être naturel commence ici
            </h1>
            <p className="text-xl mb-8 text-primary-100">
              Découvrez nos cures minceur, beauté et bien-être élaborées avec des ingrédients 100% naturels
            </p>
            <div className="flex gap-4">
              <button className="bg-white text-primary-600 px-8 py-3 rounded-lg font-semibold hover:bg-primary-50 transition-colors">
                Découvrir nos cures
              </button>
              <button className="border-2 border-white text-white px-8 py-3 rounded-lg font-semibold hover:bg-white hover:text-primary-600 transition-colors">
                Prendre rendez-vous
              </button>
            </div>
          </div>
        </div>
      </section>

      {/* Features Section */}
      <section className="py-16 bg-white">
        <div className="container mx-auto px-4">
          <div className="grid grid-cols-1 md:grid-cols-3 gap-8">
            <div className="text-center">
              <Truck className="w-12 h-12 text-primary-600 mx-auto mb-4" />
              <h3 className="text-xl font-semibold mb-2">Livraison Rapide</h3>
              <p className="text-gray-600">Livraison offerte dès 49€ d'achat</p>
            </div>
            <div className="text-center">
              <Shield className="w-12 h-12 text-primary-600 mx-auto mb-4" />
              <h3 className="text-xl font-semibold mb-2">Paiement Sécurisé</h3>
              <p className="text-gray-600">Paiement 100% sécurisé par Stripe</p>
            </div>
            <div className="text-center">
              <Leaf className="w-12 h-12 text-primary-600 mx-auto mb-4" />
              <h3 className="text-xl font-semibold mb-2">100% Naturel</h3>
              <p className="text-gray-600">Produits certifiés bio et naturels</p>
            </div>
          </div>
        </div>
      </section>

      {/* Featured Products */}
      <section className="py-16 bg-gray-50">
        <div className="container mx-auto px-4">
          <h2 className="text-3xl font-bold text-center mb-12">Nos Produits Vedettes</h2>
          <
