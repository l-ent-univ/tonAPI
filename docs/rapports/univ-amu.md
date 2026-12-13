# Rapport : Aix-Marseille Université / université entière

Date : 2026-12-13. Sources : requêtes HTTP faites avec le compte d'un étudiant (connexion par le
CAS), pages et scripts publics, code local, serveur local de tonAPI.
Les exemples doivent être synthétiques et les valeurs de compte retirées avant remise.
Provenance : **vu**, **code**, **déduit**, **inconnu**. Indiquer une référence pour chaque preuve.

## Résultat de l'ajout

- Configuration produite : `university.toml` du dossier `universities/univ-amu` (statut `beta`).
- Services utilisables avec tonAPI et preuves : connexion CAS, profil et applications du portail
  (nouveau fournisseur `esup-portillon`), devoirs Moodle, certificat de scolarité (MonDossierWeb),
  essayés le 13/12/2026 avec un compte étudiant par le serveur local (voir Vérifications).
- Emploi du temps : `ade-myplanning` déclaré, appels acceptés par ADE, mais aucun emploi du temps
  lu : ADE ne trouve aucune ressource pour le compte essayé (enseignement à distance).
- Fournisseurs encore à implémenter : notes et calendrier des épreuves de MonDossierWeb ;
  messagerie Microsoft 365.
- Prochaine action : essayer l'emploi du temps avec le compte d'un étudiant qui a des cours dans
  ADE.

## Services

| Service | Logiciel et hôte | Connexion | Preuve et provenance | État dans tonAPI |
|---|---|---|---|---|
| Emploi du temps | ADE 6.16 MyPlanning (GWT), `agenda-web-consult.univ-amu.fr/direct/myplanning.jsp` | CAS | **vu** : lien « Planning étudiant (ADE) » du portail ; version dans la page de `anonymous_cal.jsp` ; appels GWT `login`, `loadProject`, `getResourceIds` acceptés ; `getProjectList` : projets 8 (année en cours) et 2 (année passée), 13/12 | déclaré (`ade-myplanning`, projet 8) ; testé sans ressource : `service_absent` ; aucun cours lu |
| Notes | ESUP MonDossierWeb (Vaadin 7.7.11), `ent.univ-amu.fr/mdw/`, bouton « Notes & résultats » | CAS | **vu** : vue `NotesView`, deux tableaux (diplômes, étapes), colonnes Année, Code, Session, Note, Résultat, Mention, Rang, 13/12 ; détail d'une étape non ouvert | lien ; lecture non implémentée |
| Absences | Esup-Emargement, `emargement.univ-amu.fr` | **inconnu** | **vu** : lien du portail seulement | absent |
| Examens | MonDossierWeb, bouton « Calendrier des épreuves » | CAS | **vu** : bouton du menu ; vue non ouverte | lien ; lecture non implémentée |
| Devoirs | Moodle « AMeTICE », `ametice.univ-amu.fr` | CAS (`login/index.php?authCAS=CAS`) | **vu** : retour sur `/my/` avec `sesskey`, `lib/ajax/service.php` | testé (24 éléments) |
| Mail | Microsoft 365, `outlook.office.com` (domaine `etu.univ-amu.fr`) | fédération Microsoft vers `adfs.univ-amu.fr` | **vu** : lien du portail ; domaine déclaré fédéré par Microsoft (`getuserrealm.srf`), 13/12 | lien ; aucun fournisseur |
| Applications | ESUP-Portillon 2.5.14, `ent.univ-amu.fr` | CAS, puis jeton | **vu** : `GET ent-amu-backend/ent/get-menus-applications-user` (JSON, `Authorization: Bearer`), 13/12 | testé (`esup-portillon`, 50 éléments en 6 menus, 23 favoris proposés) |
| Profil | ESUP-Portillon | CAS, puis jeton | **vu** : racine de la même réponse (`name`, `firstname`, `email`, `uid`) | testé (nom, prénom, e-mail, identifiant ; ni numéro étudiant ni formation) |
| Documents | MonDossierWeb, bouton « Inscriptions » ; aussi `certscol.univ-amu.fr/index.php` | CAS | **vu** : un certificat listé puis téléchargé par `mon-dossier-web` (PDF) ; `certscol` répond directement un PDF après le CAS, 13/12 | testé (`mon-dossier-web`, 1 document, téléchargement compris) |

Ne pas confondre une page consultée dans l'ENT avec une fonction utilisable dans tonAPI.
Un résultat de `tonapi validate` ne prouve pas une intégration de bout en bout.

## Connexion observée

- Logiciel : Apereo CAS (thème de l'université, webflow avec `execution`), sans passerelle
  `/pre-otp/` : **vu**, page publique.
- Hôtes et chemins : `ident.univ-amu.fr/cas/login?service=…` → 302 vers le service avec
  `ticket=<ticket>`.
- Formulaire : `username`, `password`, `execution`, `_eventId`, `geolocation`.
- MFA : non demandé pour ce compte lors de l'essai (**vu**) ; le portail propose une
  « Authentification forte » (`mfa.univ-amu.fr`), logiciel et parcours **inconnus**.
- Cookies : `TGC`, `JSESSIONID` (CAS, service du portail, MonDossierWeb, ADE), `AG` (domaine de
  l'université), `MDWROUTE2`, `MoodleSession`, `SERVERID`, `PHPSESSID`.
- Redirections : `ent-amu-backend/ent/login?callback=<nom>` → CAS → retour avec `ticket` → 200,
  JSONP ; MonDossierWeb : `mdw/` → CAS (service `mdw/login/cas`) → 302 vers `http://…/mdw/` (en
  clair), que tonAPI suit en https, comme toute redirection en clair.

## Rattachement à la composante

| Signal | Source | Motif non personnel | Provenance |
|---|---|---|---|
| Aucune composante déclarée | aucune | aucun | **inconnu** : le portail ne donne ni composante ni formation ; composantes non étudiées |

## Fournisseur manquant ou format utile

- **ESUP-Portillon 2.5.14**, implémenté (`esup-portillon`), **vu** le 13/12/2026 :
  - page React servie à la racine de `ent.univ-amu.fr` ; adresse de son service dans le script
    public (`/ent-amu-backend/ent`), d'où `api-url` dans la configuration ;
  - `GET <api>login?callback=<nom>` : sans session, 302 vers le CAS avec cette adresse pour
    service ; au retour, `200 application/x-javascript`, corps `<nom>({ "token" : "<jeton>" })` ;
    avec `?then=<chemin>` à la place, 302 vers la page ;
  - `GET <api>get-menus-applications-user` avec `Authorization: Bearer <jeton>`, sans cookie :
    `{name, firstname, email, uid, menu: [{id, name, position, applications: [{id, actif,
    dateDebut, dateFin, fname, alerte, name, url, helpUrl, timer, description, longDescription,
    icon, color, isFavoriteByDefault, keyWord, iconSvg}]}]}` ;
  - sans jeton : 403, corps vide ; avec un jeton illisible : 500 en JSON ;
  - `icon` est une classe Font Awesome ; une adresse peut commencer par une espace ; une
    application peut figurer dans deux menus ; `dateDebut` et `dateFin` toujours vides sur ce
    compte (format **inconnu**) ;
  - autres routes relevées dans le script public, non appelées sauf la première :
    `get-user-settings`, `get-siamu`, `get-compteur`, `add-compteur-click`,
    `<message>/get-messages-user`.
- **MonDossierWeb, notes** (non implémenté) : clic sur le bouton « Notes & résultats » (même
  parcours Vaadin que le certificat) → vue `NotesView` avec deux `Table` (« Diplômes » et
  « Filières d'inscription (étapes) ») décrites dans `changes` (format Vaadin 7 : `column` avec
  `caption`, lignes `tr`) et un bouton par étape, qui ouvre le détail (non observé).
- **ADE 6.16** : `WebClientServiceProxy` `method4getProjectList(client)` → une chaîne
  `[n]{"<id>""<nom>"…` ; `getResourceIds` sans ressource → `ArrayList` vide, sans le type
  `java.lang.Integer` dans la table de chaînes ; `getResourceIds` sur le projet 1 →
  `ProjectNotFoundException`.

## Vérifications

| Vérification | Commande ou méthode | Résultat réel |
|---|---|---|
| Configuration | `tonapi validate universities` | succès : 7 universités, 0 problème |
| Détection automatique de données sensibles | `tonapi report check` sur ce rapport et le TOML | voir le résultat de la commande |
| Relecture de confidentialité | rapport et TOML relus : hôtes, chemins, noms de champs et de cookies seulement | effectuée |
| Essai réel de tonAPI | serveur local, 13/12/2026 : connexion 200 sans MFA, profil (nom, prénom, e-mail, identifiant), applications 50, devoirs 24, documents 1 puis téléchargement du PDF, emploi du temps et groupes 404 `service_absent` (aucune ressource ADE pour ce compte), notes et mail 404 (liens) | effectué pour ce compte |

## Inconnues et limites

- Emploi du temps : jamais lu. À essayer avec un compte qui a des cours dans ADE ; le numéro du
  projet change chaque année.
- Second facteur : non vu pour ce compte ; logiciel de `mfa.univ-amu.fr` inconnu.
- Notes et calendrier des épreuves : dans MonDossierWeb, non lus par tonAPI ; détail d'une étape
  jamais ouvert.
- Messagerie : Microsoft 365 derrière ADFS, hors du CAS ; aucun fournisseur.
- Absences (Esup-Emargement) : non étudiées.
- Composantes et règles de rattachement : non étudiées.
- Durée de vie du jeton du portail : non mesurée ; un jeton refusé est remplacé une fois.

Le contrôle automatique et la relecture réduisent les risques de fuite ; ils ne constituent pas
une garantie absolue d'anonymisation ni une certification de sécurité du service.
