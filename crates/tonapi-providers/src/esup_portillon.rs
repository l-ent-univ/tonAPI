//! Fournisseur `portal` pour ESUP-Portillon (`portal.kind = "esup-portillon"`), la page d'accueil
//! d'ENT d'Aix-Marseille Université (projet ESUP).
//!
//! La page est une application React ; tout vient de son service (`api-url`), en deux temps :
//! 1. `GET <api>login?callback=<nom>` : sans session, le service renvoie au CAS de l'université
//!    avec cette adresse pour service, puis répond en JSONP `<nom>({ "token" : "…" })` ;
//! 2. `GET <api>get-menus-applications-user` avec `Authorization: Bearer <jeton>` : le nom, le
//!    prénom, l'adresse et l'identifiant de l'étudiant, et ses applications rangées par menu.
//!
//! Le jeton suffit à la seconde requête, sans cookie ; il est gardé dans la session
//! (`esup-portillon.<hôte>`). Sans jeton, le service répond 403 ; avec un jeton qu'il ne lit pas,
//! 500. Un jeton gardé qui est refusé, quelle que soit la réponse, donne donc lieu à **un seul**
//! nouvel essai avec un jeton neuf. Le CAS qui redemande le mot de passe : `session_expired`.
//!
//! Les icônes sont des classes Font Awesome (`icon`), pas des images : `iconUrl` reste vide.
//! `isFavoriteByDefault` est le favori que le portail propose à tous, pas le choix de l'étudiant
//! (gardé à part par le portail, `get-user-settings`, non lu).
//!
//! [vu] Aix-Marseille Université, version 2.5.14 de la page, 13/12/2026 : les deux requêtes, les
//! statuts 403 et 500, les champs lus ici. Format des dates d'ouverture d'une application
//! (`dateDebut`, `dateFin`) [inconnu] : toujours vides sur le compte essayé, non lues.

use reqwest::header::{self, HeaderMap, HeaderValue};
use reqwest::{Method, StatusCode};
use serde_json::Value;
use tonapi_config::PortalConfig;
use tonapi_core::{App, ErrorCode, Problem, Profile};
use url::Url;

use crate::Context;
use crate::common::{id_string, root, str_field, token_key};
use crate::net::{Net, upstream};

/// Nom du logiciel dans les messages d'erreur et dans la clé du jeton gardé.
const PROVIDER: &str = "esup-portillon";
/// Nom de la fonction JSONP demandée à `login`.
const CALLBACK: &str = "tonapi";
/// Applications lues au plus : un portail réel en a une cinquantaine.
const MAX_APPS: usize = 500;

/// Racine de la page et racine de son service, chacune avec une barre finale.
fn roots(ctx: &Context<'_>) -> Result<(Url, Url), Problem> {
    match &ctx.university.university.portal {
        PortalConfig::EsupPortillon { base_url, api_url } => Ok((root(base_url), root(api_url))),
        _ => Err(Problem::new(ErrorCode::ServiceAbsent)
            .detail("aucun portail ESUP-Portillon n'est déclaré pour cette université")),
    }
}

/// Adresse qui ouvre une session du service et rend son jeton : `login`, qui renvoie au CAS avec
/// son propre service.
pub(crate) fn entry_url(api_url: &Url) -> Url {
    let api = root(api_url);
    let mut entry = api.join("login").unwrap_or(api);
    entry.query_pairs_mut().append_pair("callback", CALLBACK);
    entry
}

// Récupération

/// Profil de l'étudiant, lu à la racine de la réponse des menus.
pub(crate) async fn fetch_profile(ctx: &mut Context<'_>) -> Result<Profile, Problem> {
    let menus = fetch_menus(ctx).await?;
    Ok(parse_profile(&menus, &ctx.session.username))
}

/// Applications de l'étudiant, dans l'ordre des menus du portail.
pub(crate) async fn fetch_apps(ctx: &mut Context<'_>) -> Result<Vec<App>, Problem> {
    let (base, _) = roots(ctx)?;
    let menus = fetch_menus(ctx).await?;
    parse_apps(&menus, &base)
}

/// La réponse de `get-menus-applications-user`. Les cookies et le jeton repartent toujours dans
/// la session de l'étudiant.
async fn fetch_menus(ctx: &mut Context<'_>) -> Result<Value, Problem> {
    let (_, api) = roots(ctx)?;
    let key = token_key(PROVIDER, &api);
    let stored = ctx.session.tokens.get(&key).cloned();
    let mut net = Net::open(ctx, PROVIDER)?;
    let result = read(&mut net, &api, stored).await;
    net.save(ctx);
    match result {
        Ok((menus, token)) => {
            ctx.session.tokens.insert(key, token);
            Ok(menus)
        }
        Err(problem) => {
            // Un jeton refusé ne sert plus : la prochaine demande en prendra un neuf.
            ctx.session.tokens.remove(&key);
            Err(problem)
        }
    }
}

/// Les menus avec le jeton gardé, sinon avec un jeton neuf (une fois).
async fn read(
    net: &mut Net,
    api: &Url,
    stored: Option<String>,
) -> Result<(Value, String), Problem> {
    if let Some(token) = stored
        && let Ok(Some(menus)) = menus(net, api, &token).await
    {
        return Ok((menus, token));
    }
    let token = fresh_token(net, api).await?;
    match menus(net, api, &token).await? {
        Some(menus) => Ok((menus, token)),
        None => Err(Problem::new(ErrorCode::SessionExpired)
            .detail("le portail refuse le jeton qu'il vient de donner")),
    }
}

/// `get-menus-applications-user` avec ce jeton ; `None` si le service le refuse (401, 403).
async fn menus(net: &mut Net, api: &Url, token: &str) -> Result<Option<Value>, Problem> {
    let url = api
        .join("get-menus-applications-user")
        .map_err(|_| upstream(PROVIDER, "adresse du service illisible"))?;
    let mut headers = HeaderMap::new();
    let bearer = HeaderValue::from_str(&format!("Bearer {token}"))
        .map_err(|_| upstream(PROVIDER, "jeton du portail illisible"))?;
    headers.insert(header::AUTHORIZATION, bearer);
    headers.insert(header::ACCEPT, HeaderValue::from_static("application/json"));
    let (status, _, text) = net.request(Method::GET, url, headers, None).await?;
    match status {
        s if s.is_success() => serde_json::from_str(&text)
            .map(Some)
            .map_err(|_| upstream(PROVIDER, "menus du portail : réponse non JSON")),
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Ok(None),
        s if s.is_server_error() => Err(Problem::new(ErrorCode::ServiceUnavailable).detail(
            format!("{PROVIDER} : le portail répond HTTP {}", s.as_u16()),
        )),
        s => Err(upstream(
            PROVIDER,
            format!("menus du portail : réponse HTTP {} inattendue", s.as_u16()),
        )),
    }
}

/// Un jeton neuf : `login` du service, par le CAS de l'université s'il n'a pas de session.
async fn fresh_token(net: &mut Net, api: &Url) -> Result<String, Problem> {
    let page = net.open_protected(entry_url(api)).await?;
    let on_service = page.url.host_str() == api.host_str()
        && page.url.port_or_known_default() == api.port_or_known_default();
    if !on_service {
        return Err(upstream(PROVIDER, "la connexion a mené hors du portail"));
    }
    if page.status.is_server_error() {
        return Err(Problem::new(ErrorCode::ServiceUnavailable).detail(format!(
            "{PROVIDER} : le portail répond HTTP {}",
            page.status.as_u16()
        )));
    }
    if page.status != StatusCode::OK {
        return Err(upstream(
            PROVIDER,
            format!(
                "connexion au portail : réponse HTTP {} inattendue",
                page.status.as_u16()
            ),
        ));
    }
    parse_token(&page.body)
        .ok_or_else(|| upstream(PROVIDER, "jeton absent de la réponse de connexion"))
}

// Analyse (sans réseau)

/// Le jeton d'une réponse JSONP `<nom>({ "token" : "…" })`, ou du même objet servi seul.
pub(crate) fn parse_token(body: &str) -> Option<String> {
    let body = body.trim().trim_end_matches(';').trim_end();
    let json = match (body.find('('), body.rfind(')')) {
        (Some(open), Some(close)) if open < close && !body.starts_with('{') => {
            body.get(open + 1..close)?
        }
        _ => body,
    };
    let value: Value = serde_json::from_str(json).ok()?;
    let token = str_field(&value, "token")?.trim();
    // Un jeton part dans un en-tête : ni espace ni caractère de contrôle.
    (!token.is_empty() && token.chars().all(|c| c.is_ascii_graphic())).then(|| token.to_owned())
}

/// Texte d'un champ, sans espaces autour ; `None` s'il est absent ou vide.
fn text(value: &Value, key: &str) -> Option<String> {
    str_field(value, key)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

pub(crate) fn parse_profile(menus: &Value, username: &str) -> Profile {
    let first_name = text(menus, "firstname");
    let last_name = text(menus, "name");
    let display_name = match (&first_name, &last_name) {
        (Some(first), Some(last)) => Some(format!("{first} {last}")),
        (Some(only), None) | (None, Some(only)) => Some(only.clone()),
        (None, None) => None,
    };
    Profile {
        username: text(menus, "uid").unwrap_or_else(|| username.to_owned()),
        display_name,
        first_name,
        last_name,
        email: text(menus, "email"),
        student_number: None,
        program: None,
    }
}

/// Applications des menus, dans l'ordre du portail (`position` du menu, puis l'ordre reçu). Une
/// application rangée dans deux menus n'est gardée qu'une fois, dans le premier.
pub(crate) fn parse_apps(menus: &Value, base: &Url) -> Result<Vec<App>, Problem> {
    let list = menus
        .get("menu")
        .and_then(Value::as_array)
        .ok_or_else(|| upstream(PROVIDER, "liste des menus absente"))?;
    let mut ordered: Vec<&Value> = list.iter().filter(|menu| menu.is_object()).collect();
    ordered.sort_by_key(|menu| {
        menu.get("position")
            .and_then(Value::as_i64)
            .unwrap_or(i64::MAX)
    });

    let mut apps: Vec<App> = Vec::new();
    for menu in ordered {
        let category = text(menu, "name");
        let Some(entries) = menu.get("applications").and_then(Value::as_array) else {
            continue;
        };
        for entry in entries.iter().filter(|entry| entry.is_object()) {
            if apps.len() >= MAX_APPS {
                return Ok(apps);
            }
            // `actif: false` : application que le portail garde sans la proposer.
            if entry.get("actif").and_then(Value::as_bool) == Some(false) {
                continue;
            }
            let Some(id) = text(entry, "fname").or_else(|| id_string(entry.get("id"))) else {
                continue;
            };
            let Some(title) = text(entry, "name") else {
                continue;
            };
            let Some(url) = text(entry, "url")
                .and_then(|raw| base.join(&raw).ok())
                .filter(|url| matches!(url.scheme(), "https" | "http"))
            else {
                continue;
            };
            if apps.iter().any(|app| app.id == id) {
                continue;
            }
            apps.push(App {
                id,
                title,
                description: text(entry, "description"),
                url: url.into(),
                icon_url: None,
                category: category.clone(),
                favorite: entry.get("isFavoriteByDefault").and_then(Value::as_bool) == Some(true),
            });
        }
    }
    Ok(apps)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const MENUS: &str = include_str!("../tests/fixtures/esup_portillon/menus.json");

    fn base() -> Url {
        Url::parse("https://ent.exemple.test/").unwrap()
    }

    #[test]
    fn adresse_de_connexion_sous_le_service() {
        let api = Url::parse("https://ent.exemple.test/ent-backend/ent").unwrap();
        assert_eq!(
            entry_url(&api).as_str(),
            "https://ent.exemple.test/ent-backend/ent/login?callback=tonapi"
        );
    }

    #[test]
    fn jeton_d_une_reponse_jsonp() {
        assert_eq!(
            parse_token(r#"tonapi({ "token" : "aaa.bbb.ccc" })"#).as_deref(),
            Some("aaa.bbb.ccc")
        );
        assert_eq!(
            parse_token("tonapi({\"token\":\"aaa.bbb-_ccc\"});\n").as_deref(),
            Some("aaa.bbb-_ccc")
        );
        assert_eq!(
            parse_token(r#"{ "token" : "aaa" }"#).as_deref(),
            Some("aaa")
        );
    }

    #[test]
    fn reponse_sans_jeton_utilisable() {
        assert_eq!(parse_token(""), None);
        assert_eq!(parse_token("<html><body>Connexion</body></html>"), None);
        assert_eq!(parse_token(r#"tonapi({ "token" : "" })"#), None);
        assert_eq!(parse_token(r#"tonapi({ "erreur" : "x" })"#), None);
        assert_eq!(parse_token(r#"tonapi({ "token" : 12 })"#), None);
        // Un jeton part dans un en-tête : pas de saut de ligne.
        assert_eq!(parse_token("tonapi({ \"token\" : \"a\\r\\nb\" })"), None);
    }

    #[test]
    fn profil_complet() {
        let menus: Value = serde_json::from_str(MENUS).unwrap();
        let profile = parse_profile(&menus, "connexion");
        assert_eq!(profile.username, "cdemo");
        assert_eq!(profile.display_name.as_deref(), Some("Camille DEMO"));
        assert_eq!(profile.first_name.as_deref(), Some("Camille"));
        assert_eq!(profile.last_name.as_deref(), Some("DEMO"));
        assert_eq!(
            profile.email.as_deref(),
            Some("camille.demo@etu.exemple.test")
        );
        assert_eq!(profile.student_number, None);
    }

    #[test]
    fn profil_sans_champ_garde_l_identifiant_de_connexion() {
        let profile = parse_profile(&json!({ "menu": [] }), "connexion");
        assert_eq!(profile.username, "connexion");
        assert_eq!(profile.display_name, None);
        assert_eq!(profile.email, None);

        let profile = parse_profile(&json!({ "name": " DEMO ", "uid": "" }), "connexion");
        assert_eq!(profile.username, "connexion");
        assert_eq!(profile.display_name.as_deref(), Some("DEMO"));
        assert_eq!(profile.first_name, None);
    }

    #[test]
    fn applications_dans_l_ordre_des_menus() {
        let menus: Value = serde_json::from_str(MENUS).unwrap();
        let apps = parse_apps(&menus, &base()).unwrap();
        let read: Vec<_> = apps
            .iter()
            .map(|app| (app.id.as_str(), app.category.as_deref(), app.favorite))
            .collect();
        // Le menu « Mes outils » (position 0) passe devant « Pédagogie » (position 1), reçu
        // avant lui ; l'émargement, rangé dans les deux, reste dans le premier ; l'application
        // inactive et celle dont l'adresse n'est pas une adresse web sont écartées.
        assert_eq!(
            read,
            [
                ("carte", Some("Mes outils"), true),
                ("emargement", Some("Mes outils"), false),
                ("moodle", Some("Pédagogie"), true),
                ("planning", Some("Pédagogie"), false),
                ("412", Some("Pédagogie"), false),
            ]
        );
        let moodle = apps.iter().find(|app| app.id == "moodle").unwrap();
        assert_eq!(moodle.title, "Cours en ligne");
        // L'adresse reçue avec une espace devant est gardée sans elle.
        assert_eq!(moodle.url, "https://moodle.exemple.test/my/");
        assert_eq!(
            moodle.description.as_deref(),
            Some("Plateforme pédagogique")
        );
        assert_eq!(moodle.icon_url, None);
        // Description vide : absente. Adresse relative : sous la racine de la page.
        let help = apps.iter().find(|app| app.id == "412").unwrap();
        assert_eq!(help.description, None);
        assert_eq!(help.url, "https://ent.exemple.test/aide/");
    }

    #[test]
    fn menus_absents_ou_vides() {
        let error = parse_apps(&json!({ "uid": "cdemo" }), &base()).unwrap_err();
        assert_eq!(error.code, ErrorCode::UpstreamChanged);
        let error = parse_apps(&json!({ "menu": "aucun" }), &base()).unwrap_err();
        assert_eq!(error.code, ErrorCode::UpstreamChanged);
        assert!(
            parse_apps(&json!({ "menu": [] }), &base())
                .unwrap()
                .is_empty()
        );
        // Un menu sans liste d'applications, une entrée qui n'est pas un objet : ignorés.
        let apps = parse_apps(
            &json!({ "menu": [{ "name": "Vide" }, 3, { "name": "Un", "applications": [null, 7] }] }),
            &base(),
        )
        .unwrap();
        assert!(apps.is_empty());
    }
}
