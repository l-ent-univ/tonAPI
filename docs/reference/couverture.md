# Configuration par établissement

Ce que chaque établissement de `universities/` a de configuré, service par service : le
fournisseur déclaré, un simple lien, ou rien. Lu dans les fichiers TOML [code] ; le détail d'un
fournisseur est dans [fournisseurs.md](fournisseurs.md), celui d'un établissement dans son
rapport ([../rapports/](../rapports/)) ou dans la recherche ([../recherche/](../recherche/README.md)).

## Légende

| Mention | Sens |
|---|---|
| nom d'un fournisseur | service servi par l'API avec ce fournisseur |
| `501` | le fournisseur répond `not_implemented` pour cette configuration |
| `lien` | simple lien : `service_absent` avec `link` |
| `absent` | service non configuré |

## Matrice

| Établissement | Statut | Profil | Emploi du temps | Notes | Absences | Examens | Devoirs | Mail | Applications | Documents |
|---|---|---|---|---|---|---|---|---|---|---|
| `demo` | active | demo | demo | demo | demo | demo | demo | demo | demo | demo |
| `umontpellier` (`fac`, défaut) | beta | tiles-portal | ade-ical-link | lien | absent | absent | moodle-ajax | zimbra-rest | tiles-portal | ardemat |
| `umontpellier/iut-beziers` | beta | tiles-portal | ade-ical-link | scodoc-gateway (CAS propre) | scodoc-gateway | absent | moodle-webservice | zimbra-rest | tiles-portal | ardemat |
| `umontpellier/iut-montpellier-sete` | planned | tiles-portal | ade-ical-link | lien | absent | absent | moodle-ajax | zimbra-rest | tiles-portal | ardemat |
| `umontpellier/iut-nimes` | planned | tiles-portal | ade-ical-link | lien | absent | absent | moodle-ajax | zimbra-rest | tiles-portal | ardemat |
| `univ-amu` | beta | esup-portillon | ade-myplanning | lien | absent | lien | moodle-ajax (CAS) | lien | esup-portillon | mon-dossier-web |
| `univ-montp3` | beta | uportal5 + etudiants-api | ade-myplanning | etudiants-api | absent | etudiants-api | moodle-ajax (CAS) | bluemind | uportal5 | etudiants-api |
| `univ-rennes` (`autres`, défaut) | beta | uportal5 | ade-portal-rest | absent | absent | absent | moodle-ajax (Shibboleth) | zimbra-rest, `501` | uportal5 | mon-dossier-web |
| `univ-rennes/iut-lannion` | beta | uportal5 | ade-portal-rest | scodoc-gateway (CAS de l'université) | scodoc-gateway | absent | moodle-ajax (Shibboleth) | zimbra-rest, `501` | uportal5 | mon-dossier-web |
| `univ-rennes-2` | planned | drupal | tempo | absent | absent | absent | moodle-ajax (CAS) | zimbra-rest, `501` | drupal | mon-dossier-web |
| `univ-sorbonne-nouvelle` | planned | isorbonne | lien | absent | absent | absent | moodle-ajax (CAS) | absent | isorbonne | mon-dossier-web |

## Précisions

**Université de Montpellier** : CAS `esup-otp-gateway` avec second facteur, puis appareil
mémorisé. À l'IUT de Béziers, la composante est détectée par les attributs du portail, les notes
et les absences viennent du ScoDoc de l'IUT par son propre CAS (certificat GandiCert ajouté par
`tls.extra-ca`) et le Moodle du BUT est en connexion locale. `/v1/timetable/groups` répond `501`
avec `ade-ical-link`.

**Paul-Valéry** ([rapport](../rapports/univ-montp3.md)) : CAS Apereo ; profil uPortal complété par
l'application de scolarité (numéro étudiant, formation). Pas de composante déclarée.

**Rennes et Lannion** ([../recherche/rennes/](../recherche/rennes/README.md)) : le webmail Partage
passe par une fédération SAML, `zimbra-rest` répond `not_implemented`. Dans ADE, la sélection
personnelle d'un compte peut être vide : l'agenda vient alors de la ressource qu'ADE attribue à
l'étudiant (réponse de `ssologin`) ; l'arbre contient des nœuds au nom vide et compte 6 928
groupes. Le rattachement de Lannion repose sur une règle `ade-group-path` : à la connexion,
`ade-portal-rest` donne le chemin du groupe de l'étudiant dans l'arbre ADE. La connexion prend
alors le temps d'ouvrir la session ADE et de lire l'arbre.

**Rennes 2** ([../recherche/rennes-2.md](../recherche/rennes-2.md)) : le webmail passe par une
fédération SAML, `zimbra-rest` répond `not_implemented`. TEMPO donne aussi l'arbre des salles et
l'emploi du temps de chacune, que tonAPI sert par `/v1/timetable/tree`,
`/v1/timetable/resources` et `resources`. Les deux ADE de campus n'ont pas d'API REST.

**Aix-Marseille Université** ([rapport](../rapports/univ-amu.md)) : CAS Apereo ; profil et
applications par le service d'ESUP-Portillon ; devoirs Moodle (« AMeTICE ») ; certificat de
scolarité par MonDossierWeb (Vaadin 7.7.11). Emploi du temps : ADE 6.16, projet 8 ; un étudiant
pour qui ADE n'a aucune ressource reçoit `service_absent`. Notes et calendrier des épreuves
(MonDossierWeb) et messagerie (Microsoft 365) : liens.

**Sorbonne Nouvelle** ([../recherche/sorbonne-nouvelle.md](../recherche/sorbonne-nouvelle.md)) :
l'emploi du temps reste un lien, `ade-myplanning` ne convient pas tel quel à son ADE 6.12 [code].
