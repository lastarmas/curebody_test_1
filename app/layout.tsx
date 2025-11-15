'use client'

import './globals.css'
import { LanguageProvider } from '@/contexts/LanguageContext'
import { Header } from '@/components/Header'
import { Footer } from '@/components/Footer'

export default function RootLayout({
  children,
}: {
  children: React.ReactNode
}) {
  return (
    <html lang="en">
      <head>
        <title>Curebidy Canada - Natural Wellness | Bien-être Naturel</title>
        <meta name="description" content="Premium wellness and beauty products delivered across Canada. Produits de bien-être et beauté premium livrés partout au Canada." />
        <meta name="viewport" content="width=device-width, initial-scale=1" />
        <meta name="keywords" content="wellness, beauty, detox, natural products, Canada, bien-être, beauté, produits naturels" />
        <link rel="icon" href="/favicon.ico" />
      </head>
      <body className="font-sans">
        <LanguageProvider>
          <div className="min-h-screen bg-white flex flex-col">
            <Header />
            <main className="flex-grow">
              {children}
            </main>
            <Footer />
          </div>
        </LanguageProvider>
      </body>
    </html>
  )
}
