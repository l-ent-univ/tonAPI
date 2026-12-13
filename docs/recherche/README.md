# Recherche

Recherche datée, écrite avant ou pendant l'écriture des fournisseurs : elle n'est pas tenue à jour
avec le code. Elle sert de source pour les formats, les parcours de connexion et les pièges
observés. Pour l'état actuel, lire [../reference/fournisseurs.md](../reference/fournisseurs.md) et
[../reference/couverture.md](../reference/couverture.md).

| Dossier ou fichier | Date | Sources |
|---|---|---|
| [montpellier/](montpellier/README.md) | 13 oct. 2026, compléments jusqu'au 28 oct. | clients `lent-ios`, `tafac-ios`, `iCalFormater`, sessions de navigateur avec le compte du titulaire |
| [rennes/](rennes/README.md) | 14 oct. 2026 | code du client `tafac`, configurations de `lent-ios`, requêtes publiques sans identifiants |
| [detection-groupe.md](detection-groupe.md) | 14 oct. 2026 | code de `tafac`, documents ci-dessus |
| [rennes-2.md](rennes-2.md) | 26 nov. 2026 | code, tests et notes du client `tafac` |
| [sorbonne-nouvelle.md](sorbonne-nouvelle.md) | 26 nov. 2026 | code et tests du client `tafac` |
| [ecosysteme.md](ecosysteme.md) | 27 oct. 2026 | sources publiques citées dans le fichier |

Les marques de confiance propres à chaque document (`[confirmé]`, `[code]`, `[incertain]`…) gardent
leur sens d'origine.

## Implémenté depuis

| Sujet de recherche | Dans le code |
|---|---|
| CAS de Montpellier avec passerelle esup-otp et second facteur | `[sso] flavor = "esup-otp-gateway"`, `[sso.mfa]` |
| Lien iCal ADE lu sur prose (Montpellier) | `ade-ical-link` |
| ScoDoc derrière le CAS de l'IUT de Béziers | `scodoc-gateway` avec `sign-in = own-cas`, `POST /v1/auth/service-login` |
| Moodle BUT de Béziers par jeton | `moodle-webservice` avec `sign-in = local-password` |
| Moodle de l'université par session web | `moodle-ajax` (`entry = "cas"` ou `"shibboleth"`) |
| Zimbra par préauthentification | `zimbra-rest` |
| API des attestations `ardemat` (Montpellier, [pistes-api.md](montpellier/notes/pistes-api.md)) | `ardemat` |
| uPortal 4 avec ProlongationENT | `uportal4-prolongation` ; l'ENT de Montpellier est depuis un portail à tuiles (`tiles-portal`) |
| uPortal 5 (Rennes) | `uportal5` |
| API REST du portail ADE (Rennes) | `ade-portal-rest` |
| ScoDoc de Lannion par le CAS de l'université | `scodoc-gateway` (`university-cas`) |
| Certificat de scolarité par MonDossierWeb (Rennes, [ent.md §7](rennes/ent.md)) | `mon-dossier-web` |
| Photo de l'étudiant par la passerelle ScoDoc (Rennes, [scodoc.md](rennes/scodoc.md)) | `student_picture` (bibliothèque) |
| Rattachement à une composante | règles `[[affiliation.rules]]` ; signaux fournis seulement par `tiles-portal` (composante d'inscription, adresse) |
| Portail Drupal et TEMPO de Rennes 2 | portail `drupal`, fournisseur `tempo` |
| iSorbonne (Sorbonne Nouvelle) | portail `isorbonne` |

Non implémenté : le profil lu dans Mon Dossier Web (Montpellier), webmail Partage
derrière SAML (Rennes, Rennes 2), planning ADE 6.12 de la Sorbonne Nouvelle, détection du groupe ScoDoc vers ADE de
[detection-groupe.md](detection-groupe.md), API ScoDoc 9 REST, HyperPlanning, Celcat.

Fournisseurs écrits sans dossier de recherche ici : `ade-myplanning`, `bluemind` et
`etudiants-api` (Paul-Valéry), documentés dans [../rapports/univ-montp3.md](../rapports/univ-montp3.md).

## Ajouter une recherche

Suivre [../agents/prompts/analyser-un-etablissement.md](../agents/prompts/analyser-un-etablissement.md) et écrire dans
`docs/recherche/<Etablissement>/`. Dater chaque observation et ne recopier aucune valeur de compte.
