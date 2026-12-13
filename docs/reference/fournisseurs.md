# Fournisseurs

Un fournisseur traduit un logiciel universitaire (ADE, ScoDoc, Moodle…) vers les modèles communs
de tonAPI. Dix-sept fournisseurs distants sont branchés dans le dispatch, plus `demo`. Un essai réel
ne vaut que pour l'établissement où il a eu lieu, même si le logiciel est le même ailleurs.

État lu dans `crates/tonapi-providers/src/lib.rs` et `sso.rs` [code]. Les essais réels cités ci-dessous
sont des rappels [vu, dates indiquées] ; la matrice par établissement est dans
[couverture.md](couverture.md), qui fait foi.

## Contrat

Le contrat détaillé est dans [../../crates/tonapi-providers/README.md](../../crates/tonapi-providers/README.md).
Points principaux :

- un module par logiciel, nommé d'après le logiciel, jamais d'après une université ;
- une analyse pure (sans réseau) testée sur des fixtures synthétiques, et une fonction de
  récupération qui passe par `Net` et enregistre les cookies avec `net.save(ctx)` ;
- pas de mot de passe hors `service_login`, qui ne le garde pas ;
- un seul nouvel essai quand le service signale une session perdue ;
- champ obligatoire absent : `upstream_changed` ; panne ou délai : `service_unavailable` ;
  fonction impossible : `not_implemented` ;
- aucune donnée de l'étudiant dans les messages d'erreur ;
- dates avec fuseau, converties dans celui de l'université ; notes non numériques jamais
  converties en zéro.

## Connexion (commune)

| Élément | Variantes | Essai réel |
|---|---|---|
| CAS de l'université (`[sso] kind = "cas"`) | `apereo`, `esup-otp-gateway`, `phpcas` | `esup-otp-gateway` avec second facteur puis appareil mémorisé : Université de Montpellier (compte de l'IUT de Béziers), 27/10/2026 [vu]. `apereo` sans second facteur : Paul-Valéry, 27/10/2026 [vu]. `phpcas` : CAS de l'IUT de Béziers pour ScoDoc, 27/10/2026 [vu] |
| Second facteur esup-otp (`[sso.mfa]`) | notification, code | Montpellier, 27/10/2026 [vu] ; Rennes jamais essayé |
| Fédération SAML (`[sso.saml]`) | Moodle `entry = "shibboleth"` | Université de Rennes : IUT de Lannion, 15/11/2026, puis 25/11/2026 [vu] |
| `demo` | identifiants `demo` / `demo` | sans service distant |

## Catalogue par logiciel

### Emploi du temps (ADE)

ADE n'a pas une interface unique : selon sa version et son déploiement, un établissement expose
un flux iCal, le client MyPlanning ou le portail web. Chaque interface est un fournisseur à part,
rangé dans `crates/tonapi-providers/src/ade/`. Le numéro de version d'ADE n'est pas visible d'un
compte étudiant [vu, Rennes, 15/11/2026] : on choisit le fournisseur d'après l'interface observée.

| Ce qu'on observe dans le navigateur | Fournisseur |
|---|---|
| un lien iCal `direct_cal.jsp?data=…` proposé par une application de l'ENT | `ade-ical-link` |
| une page `direct/myplanning.jsp` et des requêtes `…ServiceProxy` (GWT) | `ade-myplanning` |
| une adresse en `/portal/` et des requêtes `RestApi/portal/…` | `ade-portal-rest` |

L'arbre des ressources (`/v1/timetable/tree`, `/v1/timetable/resources`) est servi par
`ade-portal-rest` et la démo (groupes, enseignants, salles) et par `tempo` (salles seulement) :
les autres fournisseurs répondent `not_implemented`. Rennes 2 a un ADE sans portail ni API REST
[vu, 27/11/2026, sans compte], que TEMPO lit pour ses étudiants : voir
[../recherche/rennes-2.md](../recherche/rennes-2.md).

Deux déploiements d'une même interface diffèrent aussi. À Rennes, la sélection personnelle peut
être vide alors qu'ADE attribue une ressource à l'étudiant, l'arbre contient des nœuds au nom
vide et compte 6 928 groupes [vu, 15/11/2026]. Ces écarts se corrigent dans le fournisseur, par
une analyse tolérante et un test, pas par un nouveau fournisseur.

| Fournisseur | Parcours | Essai réel | Limites |
|---|---|---|---|
| `ade-ical-link` | page authentifiée qui contient le lien `direct_cal.jsp` (prose à Montpellier), puis flux iCal | Université de Montpellier (compte de l'IUT de Béziers), 27/10/2026 [vu] | `/v1/timetable/groups` et `resources` répondent `not_implemented` : le flux ne contient que les séances de l'étudiant |
| `ade-myplanning` | appels GWT-RPC de MyPlanning pour les ressources de l'étudiant, puis `anonymous_cal.jsp` | Paul-Valéry, 27/10/2026, groupes compris [vu] ; Aix-Marseille (ADE 6.16), 13/12/2026 : mêmes appels acceptés, mais aucune ressource pour le compte essayé (`service_absent`), aucun emploi du temps lu | types GWT d'ADE 6.x ; groupes limités à ceux de l'étudiant ; `resources` répond `not_implemented` |
| `ade-portal-rest` | API REST du portail ADE (`sso/accessToken`, `ssologin`, projets) ; ressources demandées (`resources`), sinon la sélection personnelle, sinon celles qu'ADE attribue, toutes dans une requête ; `color` et `activityId` de chaque séance ; arbre des ressources (`resourcestree`) : groupes, enseignants et salles, en arbre (`/v1/timetable/tree`) ou en liste avec recherche (`/v1/timetable/resources`) | IUT de Lannion, 15/11/2026, groupes compris [vu] ; Université de Rennes, 25/11/2026 : ressources demandées, `color` et `activityId` [vu] ; IUT de Lannion, 27/11/2026 : arbre (9 298 nœuds de groupes, 8 313 d'enseignants, 2 436 de salles), recherche, emploi du temps d'une salle, d'un enseignant et des deux à la fois, `not_found` pour une ressource inconnue [vu] | format d'une sélection personnelle non vide [inconnu] ; l'arbre (3 Mo) est gardé une demi-heure en mémoire par portail, projet et profil ADE : deux comptes du même profil sont supposés lire le même arbre [déduit] ; la matière d'une séance et l'identifiant de ses participants ne sont pas rendus |

### Emploi du temps (autres logiciels)

| Fournisseur | Parcours | Essai réel | Limites |
|---|---|---|---|
| `tempo` | TEMPO (Rennes 2) : `api/events?start=…&end=…` en JSON pour les séances de l'étudiant ; la page `rooms` pour l'arbre des salles (`/v1/timetable/tree`, `/v1/timetable/resources`) ; `api/room/<salle>` pour l'emploi du temps d'une salle demandée en `resources`, une requête par salle ; le lien joint à une séance (`link`) ; sans session (401, ou page qui renvoie au CAS), le CAS avec le service `<tempo>/auth`, puis une seule relecture | Rennes 2, 27/11/2026 : semaine de l'étudiant, 118 dossiers et 524 salles, recherche, emploi du temps d'une et de deux salles [vu] | pas de groupes : `/v1/timetable/groups` répond `not_implemented`, et seule une salle se demande en `resources` ; l'arbre des salles est lu dans une page HTML (546 Ko), relue à chaque demande ; journée entière rendue de minuit à minuit, jamais vue ; compte d'un autre campus jamais essayé |

### Notes et absences

| Fournisseur | Parcours | Essai réel | Limites |
|---|---|---|---|
| `scodoc-gateway` | Passerelle ScoDoc (`services/data.php`), par le CAS de l'université ou un CAS de composante (`own-cas`) ; relevé d'un autre semestre (`relevéEtudiant`), message du département, répartition d'une évaluation (`listeNotes`), relevé PDF (`bulletin_PDF.php`), photo de l'étudiant (`getStudentPic`, par la bibliothèque seulement : `student_picture`, sans route `/v1`) | IUT de Béziers, CAS propre, 27/10/2026 [vu] ; IUT de Lannion, CAS de l'université, 15/11/2026, puis 25/11/2026 : relevé étendu (promotion, poids par UE, couleurs, groupes, crédits), autre semestre, message du département (vide), répartition et relevé PDF [vu] | second facteur d'un CAS de composante `not_implemented` ; `local-password` `not_implemented` ; rangs, bonus, malus, capitalisation, décisions de jury, rattrapages et relevé non publié jamais vus en réel (absents du compte essayé) : formes lues dans le code de la passerelle et de tafac ; une répartition relit le relevé du semestre à chaque demande ; photo jamais essayée par tonAPI [code, portée de tafac] : ce que la passerelle répond sans photo [inconnu], toute réponse qui n'est pas une image donne `not_found` |
| `etudiants-api` (notes) | application de scolarité, `api/etudiants/notes` | Paul-Valéry, 27/10/2026 : réponse sans semestre [vu] | format d'une note réelle [inconnu], lu dans le code client |

### Examens

| Fournisseur | Parcours | Essai réel | Limites |
|---|---|---|---|
| `etudiants-api` | `api/etudiants/calendrier` | Paul-Valéry, 27/10/2026 : liste vide [vu] | formats des dates et durées déduits du code client [déduit] |

### Devoirs (Moodle)

| Fournisseur | Parcours | Essai réel | Limites |
|---|---|---|---|
| `moodle-ajax` | entrée CAS (`authCAS=CAS`) ou Shibboleth, `sesskey` de la page, `lib/ajax/service.php` | Paul-Valéry, 27/10/2026 [vu] ; Aix-Marseille, 13/12/2026 : 24 échéances [vu] ; Université de Rennes par Shibboleth, 15/11/2026 et 25/11/2026, devoirs rendus compris le 25/11 [vu] | devoirs rendus déduits des événements à venir sans `action` (`core_calendar_get_calendar_upcoming_view`, dans le même lot que les « à faire ») : une déduction, vue à Rennes seulement |
| `moodle-webservice` | `login/token.php` avec le mot de passe local, puis web service REST | IUT de Béziers (Moodle BUT), 27/10/2026 [vu] | seulement `sign-in = local-password` : pas de jeton par le CAS (`not_implemented`) |

### Mail

| Fournisseur | Parcours | Essai réel | Limites |
|---|---|---|---|
| `zimbra-rest` | CAS puis préauthentification (`ZM_AUTH_TOKEN`), SOAP `SearchRequest` | Université de Montpellier (compte de l'IUT de Béziers), 27/10/2026 [vu] | webmail derrière une fédération SAML : `not_implemented` [code] ; 20 derniers messages |

[code, 27/11/2026] Pour Tafac, `zimbra::webmail` ouvre aussi un webmail Zimbra derrière une fédération
SAML (RENATER Partage à Rennes et à Rennes 2) : chaîne webmail → fournisseur de service →
fournisseur d'identité → CAS → POST SAML, avec une copie des cookies de la session ; chaque saut et
l'origine finale vérifiés contre une liste de domaines donnée par l'appelant (`SignInDomains`),
vingt sauts au plus, 45 s en tout. Puis SOAP en JSON (lecture, dossiers, actions, brouillons,
envoi, signatures, suggestions), pièces jointes et envoi de fichiers au fil de l'eau. Les règles
communes à tout webmail (adresses, noms, objets, pièces jointes, nettoyages du HTML) sont dans
`mail`, l'analyse des réponses de Zimbra dans `zimbra::{listing, folders, prefs, identities,
signatures, autocomplete, upload, search, message, compose}`. Testé contre de faux serveurs
seulement ; la route `/v1/mail/inbox` de tonAPI garde son propre parcours (pas de liste de domaines
dans la configuration), d'où son `not_implemented` derrière SAML.
| `bluemind` | CAS, clé de `webapp/session-infos.js`, API REST | Paul-Valéry, 27/10/2026 [vu] | boîte de réception, 20 derniers messages |

### Portail : applications, profil, composante

`apps` et `profile` utilisent `provider = "portal"` ; le logiciel vient de `[portal]`.

| Portail | Parcours | Essai réel | Limites |
|---|---|---|---|
| `tiles-portal` | client CAS du portail, `api/cas-attributes`, `api/tiles` | Université de Montpellier (compte de l'IUT de Béziers), 27/10/2026 : profil, applications, détection de la composante [vu] | logiciel non identifié ; seul portail qui fournit des signaux de composante |
| `uportal5` | `layout.json`, lien de chaque portlet dans son fragment, profil par `userinfo` ou `session.json` et `people` | Paul-Valéry, 27/10/2026, sans `userinfo` [vu] | uPortal 5 de Rennes jamais essayé ; portlets techniques présents dans la liste |
| `uportal4-prolongation` | `layout.jsp` (JSONP) | aucun : faux serveurs seulement ; l'ENT de Montpellier a changé depuis la recherche | |
| `drupal` | pages d'un portail Drupal derrière le CAS : classe `user-logged-in` du `<body>`, nom sur `user`, outils sur la page de `[portal.catalogue]` | aucun : porté du code de Tafac pour Rennes 2 (`server/portalSession.js`), faux serveurs seulement [code] | ni identifiant ni e-mail dans le profil ; champ du nom, vue et chemin des outils propres au site, donnés par la configuration |
| `isorbonne` | page d'accueil d'iSorbonne (`secure/index.xhtml`) : lien de déconnexion pour le nom, tuiles pour les applications | aucun : porté du code de Tafac pour la Sorbonne Nouvelle, faux serveurs seulement [code] | ni identifiant ni e-mail dans le profil ; portail propre à une université |
| `esup-portillon` | service de la page ESUP-Portillon : `login?callback=…` passe par le CAS et rend un jeton en JSONP, puis `get-menus-applications-user` avec `Authorization: Bearer` ; jeton gardé dans la session | Aix-Marseille, 13/12/2026 : connexion, profil (nom, prénom, adresse, identifiant), 50 applications en 6 menus [vu] | pas d'icône (classes Font Awesome) ; `favorite` est le favori proposé par le portail, pas le choix de l'étudiant ; dates d'ouverture d'une application non lues [inconnu] ; un jeton refusé répond 403 ou 500 : un nouvel essai avec un jeton neuf dans les deux cas |

Le profil peut être complété par l'application de scolarité
(`record = { kind = "etudiants-api", … }`) : numéro étudiant et formation, vus à Paul-Valéry le
27/10/2026.

### Documents

| Fournisseur | Parcours | Essai réel | Limites |
|---|---|---|---|
| `etudiants-api` | `api/etudiants/attestations`, fichier en PDF ; `certificate-url` ajouté comme lien | Paul-Valéry, 27/10/2026 : certificat en lien, aucune attestation [vu] | téléchargement d'une attestation jamais essayé |
| `ardemat` | ticket CAS demandé pour l'application sans le consommer, `api/etudiants/<ticket>`, `api/attestations/download` | IUT de Béziers, 28/10/2026 : liste 200 sans attestation [vu] | téléchargement d'un vrai PDF jamais essayé |
| `mon-dossier-web` | ESUP MonDossierWeb (Vaadin 7 ou 8) derrière le CAS : page d'accueil, ouverture de l'interface, clic sur « Inscriptions », puis le PDF de chaque certificat de scolarité (`APP/connector/…`) | Aix-Marseille (Vaadin 7.7.11), 13/12/2026 : un certificat listé et téléchargé (PDF) [vu] ; parcours porté du serveur de tafac, qui le fait à Rennes [code] | certificats de scolarité seulement : les notes (« Notes & résultats ») et le calendrier des épreuves de l'application ne sont pas lus ; une interface rouverte à chaque lecture ; deux lectures simultanées avec la même session se gênent ; libellé « Inscriptions » et thème `valo-ul` non configurables ; Rennes (Vaadin 8) et Montpellier jamais essayés |

### Démonstration

`demo` sert des données fictives pour chaque service de l'université `demo`.

## Options de service

`options.timeout-secs` n'est lu que par `scodoc-gateway` (défaut 20 s). `options.cache-ttl-secs`
n'est lu par aucun fournisseur. Les délais globaux des routes s'appliquent à tous
([api.md](../guide/api.md#limites)).

## Ajouter un fournisseur

1. Lire [../../crates/tonapi-providers/README.md](../../crates/tonapi-providers/README.md) et un module
   voisin.
2. Ajouter la variante dans `crates/tonapi-config/src/services.rs`, régénérer `schema/`.
3. Écrire l'analyse pure et ses tests, puis la récupération et un test de bout en bout contre un
   faux serveur (`crates/tonapi-providers/tests/<logiciel>_mock.rs`).
4. Brancher le bras dans `crates/tonapi-providers/src/lib.rs`.
5. Mettre à jour cette page, [couverture.md](couverture.md) et la fiche de la console
   (`console/donnees.js`).

Détails et vérifications : [developpement.md](../guide/developpement.md).
