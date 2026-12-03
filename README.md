```text
 _   _            _                 ____  _______     __
| \ | | ___   ___| |___  ___  _ __ |  _ \| ____\ \   / /
|  \| |/ _ \ / _ \ / __|/ _ \| '_ \| | | |  _|  \ \ / /
| |\  | (_) |  __/ \__ \ (_) | | | | |_| | |___  \ V /
|_| \_|\___/ \___|_|___/\___/|_| |_|____/|_____|  \_/
```

# LinkBox

**LinkBox** est une petite application web full-stack qui permet d'enregistrer, consulter, filtrer et supprimer des favoris : un titre, une URL et éventuellement un tag. J'ai créé ce projet pour découvrir Rust appliqué au développement web full-stack, avec une seule stack du serveur jusqu'à l'interface : Leptos pour le rendu SSR et l'hydratation, Axum pour le serveur HTTP, SQLx et SQLite pour la persistance, le tout sans écrire une ligne de JavaScript ni utiliser de toolchain Node.js.

## Fonctionnalités

- Ajouter un favori avec un titre obligatoire, une URL obligatoire commençant par `http://` ou `https://`, et un tag facultatif.
- Afficher les favoris du plus récent au plus ancien, avec leur titre, leur URL cliquable, leur tag et leur date de création.
- Supprimer un favori.
- Filtrer la liste par tag, avec une requête exécutée côté serveur.
- Valider les données côté serveur et afficher les messages d'erreur dans l'interface.
- Exposer `GET /health`, qui répond `200 ok`.
- Conserver les données dans un volume Docker nommé, y compris après un redémarrage du conteneur.

## Stack technique

| Composant | Version / choix |
| --- | --- |
| Langage | Rust 1.100.1 |
| Framework UI | Leptos 0.8.23 (SSR + hydratation) |
| Build front | cargo-leptos 0.3.13, cible `wasm32-unknown-unknown` |
| Serveur HTTP | Axum 0.8, intégré via `leptos_axum` |
| Base de données | SQLite via SQLx 0.8.6 |
| Communication | Fonctions serveur Leptos (`#[server]`) uniquement |
| Migrations | SQLx, exécutées automatiquement au démarrage |
| Interface | HTML/CSS généré par Leptos, sans JavaScript écrit à la main |

## Démarrage avec Docker

```bash
docker compose up --build
```

L'application est ensuite disponible sur <http://localhost:3000>.

Commandes utiles :

```bash
# Suivre les logs
docker compose logs -f

# Arrêter l'application en conservant les données
docker compose down

# Arrêter l'application et supprimer la base SQLite
docker compose down -v
```

L'image est construite en deux étapes :

1. **Builder** : image Rust avec la cible WASM et `cargo-leptos`. Les dépendances sont compilées une première fois dans une couche mise en cache, puis réutilisées lors de la compilation du vrai code.
2. **Runtime** : image Debian slim contenant uniquement le binaire du serveur, les assets générés, les certificats CA et `curl` pour le healthcheck. Le processus tourne avec l'utilisateur non-root `linkbox` (UID/GID `10001`).

Le fichier `docker-compose.yml` expose le port `3000`, monte le volume `linkbox-data` sur `/data`, définit les variables d'environnement nécessaires et vérifie `/health` toutes les 10 secondes.

## Développement local avec cargo-leptos

Prérequis :

- Rust stable avec la cible `wasm32-unknown-unknown`.
- `cargo-leptos` 0.3.13.

```bash
rustup target add wasm32-unknown-unknown
cargo install cargo-leptos --version 0.3.13 --locked

cargo leptos watch
```

L'application démarre sur <http://127.0.0.1:3000>. En local, la base SQLite est créée dans `sqlite://linkbox.db` à la racine du projet. La variable `DATABASE_URL` permet d'utiliser un autre chemin.

Pour produire un build de production sans Docker :

```bash
cargo leptos build --release

DATABASE_URL=sqlite://linkbox.db \
LEPTOS_SITE_ROOT=target/site \
LEPTOS_SITE_ADDR=127.0.0.1:3000 \
LEPTOS_ENV=PROD \
./target/release/linkbox
```

## Tests et qualité

```bash
cargo test --features ssr
cargo fmt --check
cargo clippy --all-targets --features ssr -- -D warnings
cargo clippy --target wasm32-unknown-unknown \
  --no-default-features --features hydrate -- -D warnings
```

La suite de tests couvre les règles de validation ainsi que les fonctions SQLite : insertion, liste du plus récent au plus ancien, filtrage par tag, liste des tags et suppression. Les chemins de requête n'utilisent pas `unwrap()` : les erreurs sont propagées et transformées en messages exploitables par l'interface.

## Configuration

| Variable | Rôle | Valeur par défaut Docker |
| --- | --- | --- |
| `DATABASE_URL` | Chaîne de connexion SQLite | `sqlite:///data/linkbox.db` |
| `LEPTOS_SITE_ADDR` | Adresse d'écoute | `0.0.0.0:3000` |
| `LEPTOS_SITE_ROOT` | Dossier des assets générés | `site` |
| `LEPTOS_OUTPUT_NAME` | Nom de sortie cargo-leptos | `linkbox` |
| `LEPTOS_ENV` | Environnement Leptos | `PROD` |

Les migrations sont embarquées dans le binaire avec `sqlx::migrate!` et exécutées au démarrage. Un volume vide est donc initialisé automatiquement au premier lancement.

## Structure du projet

```text
.
├── Cargo.toml                  # Configuration Leptos / cargo-leptos
├── Dockerfile                  # Builder multi-stage + runtime slim
├── docker-compose.yml          # Port, volume, variables, healthcheck
├── migrations/
│   └── 0001_create_bookmarks.sql
├── public/
│   ├── favicon.svg
│   └── style.css
└── src/
    ├── main.rs                 # Serveur Axum, /health, démarrage SQLite
    ├── lib.rs                  # Point d'entrée de l'hydratation
    ├── app.rs                  # Interface Leptos et composants
    ├── models.rs               # DTO partagés et erreur typée
    └── server/
        ├── mod.rs
        ├── api.rs              # Fonctions #[server] (toute l'API client)
        ├── db.rs               # Requêtes SQLx et tests base de données
        ├── state.rs            # AppState avec le pool SQLx
        └── validation.rs       # Règles de validation et tests
```

Toute la communication client-serveur passe par les fonctions serveur Leptos de `src/server/api.rs` ; il n'y a pas de couche REST ou GraphQL écrite à la main.

## Limites et choix assumés

- Pas d'authentification ni de comptes : la liste de favoris est globale.
- Les dates sont affichées en UTC, à la seconde près.
- Le filtre par tag est un menu déroulant dont la requête est faite côté serveur ; il n'est pas reflété dans l'URL.
- Les erreurs de validation passent par le protocole d'erreur des fonctions serveur Leptos (statut HTTP 500) avant d'être décodées et affichées clairement dans l'interface.
- Le premier build Docker prend plusieurs minutes, le temps de compiler `cargo-leptos` et les dépendances ; les builds suivants profitent du cache.

---

Réalisé par **NoelsonDEV** pour découvrir Rust et le développement web full-stack.
