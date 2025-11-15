'use client'

import Link from 'next/link';
import { useLanguage } from '@/contexts/LanguageContext';
import { Mail, Phone, MapPin, Facebook, Instagram, Twitter } from 'lucide-react';

export function Footer() {
  const { t, locale } = useLanguage();

  const footerContent = {
    en: {
      company: {
        title: 'Company',
        about: 'About Us',
        contact: 'Contact',
        careers: 'Careers',
        blog: 'Blog',
      },
      products: {
        title: 'Products',
        detox: 'Detox Cures',
        beauty: 'Beauty Products',
        immunity: 'Immunity Boosters',
        wellness: 'Wellness',
      },
      support: {
        title: 'Support',
        faq: 'FAQ',
        shipping: 'Shipping Info',
        returns: 'Returns & Refunds',
        privacy: 'Privacy Policy',
        terms: 'Terms of Service',
      },
      contact: {
        title: 'Contact Us',
        email: 'support@curebidy.ca',
        phone: '1-800-WELLNESS',
        address: 'Toronto, ON, Canada',
      },
      newsletter: {
        title: 'Newsletter',
        description: 'Subscribe to receive exclusive offers and wellness tips',
        placeholder: 'Your email address',
        subscribe: 'Subscribe',
      },
      copyright: '© 2024 Curebidy Canada. All rights reserved.',
      madeWith: 'Made with ❤️ in Canada',
    },
    fr: {
      company: {
        title: 'Entreprise',
        about: 'À propos',
        contact: 'Contact',
        careers: 'Carrières',
        blog: 'Blog',
      },
      products: {
        title: 'Produits',
        detox: 'Cures Détox',
        beauty: 'Produits Beauté',
        immunity: 'Renforcement Immunitaire',
        wellness: 'Bien-être',
      },
      support: {
        title: 'Support',
        faq: 'FAQ',
        shipping: 'Infos Livraison',
        returns: 'Retours & Remboursements',
        privacy: 'Politique de Confidentialité',
        terms: 'Conditions d\'Utilisation',
      },
      contact: {
        title: 'Nous Contacter',
        email: 'support@curebidy.ca',
        phone: '1-800-WELLNESS',
        address: 'Toronto, ON, Canada',
      },
      newsletter: {
        title: 'Infolettre',
        description: 'Abonnez-vous pour recevoir des offres exclusives et conseils bien-être',
        placeholder: 'Votre adresse courriel',
        subscribe: 'S\'abonner',
      },
      copyright: '© 2024 Curebidy Canada. Tous droits réservés.',
      madeWith: 'Fait avec ❤️ au Canada',
    },
  };

  const content = footerContent[locale];

  return (
    <footer className="bg-gray-900 text-gray-300">
      <div className="container mx-auto px-4 py-12">
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-5 gap-8">
          {/* Company Info */}
          <div>
            <h3 className="text-white text-lg font-semibold mb-4">Curebidy</h3>
            <p className="text-sm mb-4">
              {locale === 'en'
                ? 'Your trusted partner for natural wellness products across Canada.'
                : 'Votre partenaire de confiance pour les produits de bien-être naturels au Canada.'}
            </p>
            <div className="flex space-x-4">
              <a href="#" className="hover:text-emerald-400 transition-colors">
                <Facebook className="h-5 w-5" />
              </a>
              <a href="#" className="hover:text-emerald-400 transition-colors">
                <Instagram className="h-5 w-5" />
              </a>
              <a href="#" className="hover:text-emerald-400 transition-colors">
                <Twitter className="h-5 w-5" />
              </a>
            </div>
          </div>

          {/* Company Links */}
          <div>
            <h4 className="text-white font-semibold mb-4">{content.company.title}</h4>
            <ul className="space-y-2 text-sm">
              <li><Link href="/about" className="hover:text-emerald-400 transition-colors">{content.company.about}</Link></li>
              <li><Link href="/contact" className="hover:text-emerald-400 transition-colors">{content.company.contact}</Link></li>
              <li><Link href="/careers" className="hover:text-emerald-400 transition-colors">{content.company.careers}</Link></li>
              <li><Link href="/blog" className="hover:text-emerald-400 transition-colors">{content.company.blog}</Link></li>
            </ul>
          </div>

          {/* Products Links */}
          <div>
            <h4 className="text-white font-semibold mb-4">{content.products.title}</h4>
            <ul className="space-y-2 text-sm">
              <li><Link href="/products/detox" className="hover:text-emerald-400 transition-colors">{content.products.detox}</Link></li>
              <li><Link href="/products/beauty" className="hover:text-emerald-400 transition-colors">{content.products.beauty}</Link></li>
              <li><Link href="/products/immunity" className="hover:text-emerald-400 transition-colors">{content.products.immunity}</Link></li>
              <li><Link href="/products/wellness" className="hover:text-emerald-400 transition-colors">{content.products.wellness}</Link></li>
            </ul>
          </div>

          {/* Support Links */}
          <div>
            <h4 className="text-white font-semibold mb-4">{content.support.title}</h4>
            <ul className="space-y-2 text-sm">
              <li><Link href="/faq" className="hover:text-emerald-400 transition-colors">{content.support.faq}</Link></li>
              <li><Link href="/shipping" className="hover:text-emerald-400 transition-colors">{content.support.shipping}</Link></li>
              <li><Link href="/returns" className="hover:text-emerald-400 transition-colors">{content.support.returns}</Link></li>
              <li><Link href="/privacy" className="hover:text-emerald-400 transition-colors">{content.support.privacy}</Link></li>
              <li><Link href="/terms" className="hover:text-emerald-400 transition-colors">{content.support.terms}</Link></li>
            </ul>
          </div>

          {/* Contact Info */}
          <div>
            <h4 className="text-white font-semibold mb-4">{content.contact.title}</h4>
            <ul className="space-y-3 text-sm">
              <li className="flex items-start">
                <Mail className="h-4 w-4 mr-2 mt-0.5 flex-shrink-0" />
                <a href={`mailto:${content.contact.email}`} className="hover:text-emerald-400 transition-colors">
                  {content.contact.email}
                </a>
              </li>
              <li className="flex items-start">
                <Phone className="h-4 w-4 mr-2 mt-0.5 flex-shrink-0" />
                <a href={`tel:${content.contact.phone}`} className="hover:text-emerald-400 transition-colors">
                  {content.contact.phone}
                </a>
              </li>
              <li className="flex items-start">
                <MapPin className="h-4 w-4 mr-2 mt-0.5 flex-shrink-0" />
                <span>{content.contact.address}</span>
              </li>
            </ul>
          </div>
        </div>

        {/* Bottom Bar */}
        <div className="border-t border-gray-800 mt-8 pt-8">
          <div className="flex flex-col md:flex-row justify-between items-center text-sm">
            <p>{content.copyright}</p>
            <p className="mt-2 md:mt-0">{content.madeWith}</p>
          </div>
        </div>
      </div>
    </footer>
  );
}
