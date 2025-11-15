'use client'

import { useLanguage } from '@/contexts/LanguageContext';
import { Button } from '@/components/ui/button';
import { Globe } from 'lucide-react';

export function LanguageSwitcher() {
  const { locale, setLocale } = useLanguage();

  return (
    <div className="flex items-center gap-2">
      <Globe className="h-4 w-4 text-gray-600" />
      <div className="flex gap-1">
        <Button
          variant={locale === 'en' ? 'default' : 'ghost'}
          size="sm"
          onClick={() => setLocale('en')}
          className="h-8 px-3"
        >
          EN
        </Button>
        <Button
          variant={locale === 'fr' ? 'default' : 'ghost'}
          size="sm"
          onClick={() => setLocale('fr')}
          className="h-8 px-3"
        >
          FR
        </Button>
      </div>
    </div>
  );
}
