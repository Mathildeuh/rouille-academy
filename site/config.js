// Configuration des comptes (facultatif). Vide : le site marche sans compte, la progression reste dans le navigateur.
// Remplis ces deux valeurs (ou les variables SUPABASE_URL / SUPABASE_ANON_KEY du dépôt GitHub, que la CI injecte ici)
// pour activer la connexion GitHub et Discord. Voir docs/COMPTES.md.
// La clé « anon » de Supabase est publique par conception : la sécurité repose sur les règles RLS de supabase/schema.sql.
window.ROUILLE_CONFIG = {
  supabaseUrl: '',
  supabaseAnonKey: '',
  // Adresse du site en ligne. L'extension VS Code y lit config.js quand ce fichier-ci est vide.
  siteUrl: 'https://mathildeuh.github.io/rouille-academy/',
};
