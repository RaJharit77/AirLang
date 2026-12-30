# Mise à jour automatique du site AirLang

Le workflow `Release` de ce dépôt appelle l’API de révalidation du site pour un tag `v*`.

## Configuration

Créer une valeur aléatoire `REVALIDATE_SECRET` et la définir aux deux endroits suivants :

- dans les secrets Actions de `RaJharit77/AirLang` ;
- dans les variables d’environnement de production du projet Vercel `AirLang-Website`.

Le secret doit être identique aux deux endroits. Ne jamais le committer, l’afficher dans les logs ou le transmettre dans le chat.

## Flux

1. La release est créée pour un tag `v*`.
2. Le job `notify-website` envoie `POST https://airlang-official-website.vercel.app/api/revalidate` avec l’en-tête `Authorization: Bearer …` et le tag dans le corps JSON. Il peut s’exécuter même si une plateforme de build échoue, puisque la release existe.
3. L’appel utilise trois retries avec un délai de cinq secondes, un timeout de connexion de dix secondes et un timeout total de trente secondes par tentative. Le job est borné à cinq minutes.
4. Le site vérifie le secret, puis invalide le tag de cache `airlang`. La prochaine visite recharge les versions, le guide, la référence et l’installation depuis AirLang. Aucun push sur `main` ni nouveau déploiement Vercel n’est nécessaire pour une mise à jour des seules docs.

Si `REVALIDATE_SECRET` est absent côté AirLang, le job affiche une notice sans faire échouer la release. Le site utilisera alors son cache automatique.

Si le secret est présent mais que l’appel Vercel échoue, `curl --fail-with-body` fait échouer le job afin de rendre la configuration défectueuse visible.
