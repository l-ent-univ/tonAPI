//! Fournisseur `portal` (ESUP-Portillon) contre un faux service local et un faux CAS : `login`
//! renvoie au CAS sans session et rend un jeton en JSONP, `get-menus-applications-user` n'accepte
//! que le dernier jeton rendu. Aucune requête ne quitte cet ordinateur.

mod common;

use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Body;
use axum::extract::State;
use axum::http::{HeaderMap, Response, StatusCode, Uri, header};
use chrono::Utc;
use serde_json::json;
use tonapi_config::ResolvedUniversity;
use tonapi_core::ErrorCode;
use tonapi_providers::{Context, LoginInput, LoginOutcome, NetSettings, apps, login, profile};
use tonapi_session::{SessionData, StoredCookie};

use common::{CAS_PASSWORD, CAS_TICKET, CAS_USER, Cas, has_cookie, query};

const MENUS: &str = include_str!("fixtures/esup_portillon/menus.json");
const API: &str = "/ent-backend/ent";

// Faux service

#[derive(Default)]
struct Portal {
    /// Adresse du faux CAS (`http://localhost:<port>/cas/`).
    cas: String,
    /// Sa propre adresse (`http://127.0.0.1:<port>`).
    base: String,
    /// Sessions ouvertes jusqu'ici : la dernière est la seule reconnue.
    sessions: u32,
    /// Jetons rendus jusqu'ici : le dernier est le seul accepté.
    tokens: u32,
    /// Le service répond 503 à tout.
    down: bool,
    /// `login` rend une page au lieu du jeton.
    no_token: bool,
    /// Les menus refusent tout jeton (403).
    refuse: bool,
    /// Requêtes reçues sur `login` et sur les menus.
    logins: u32,
    menus: u32,
}

type Shared = Arc<Mutex<Portal>>;

fn reply(status: StatusCode, kind: &str, body: &str) -> Response<Body> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, kind)
        .body(Body::from(body.to_owned()))
        .unwrap()
}

async fn portal_handler(
    State(state): State<Shared>,
    uri: Uri,
    headers: HeaderMap,
) -> Response<Body> {
    let mut portal = state.lock().unwrap();
    if portal.down {
        return reply(StatusCode::SERVICE_UNAVAILABLE, "text/html", "Maintenance");
    }
    if uri.path() == format!("{API}/get-menus-applications-user") {
        portal.menus += 1;
        let Some(bearer) = headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
        else {
            // Sans jeton, le service répond 403 sans corps.
            return reply(StatusCode::FORBIDDEN, "text/plain", "");
        };
        if portal.refuse {
            return reply(StatusCode::FORBIDDEN, "text/plain", "");
        }
        if portal.tokens == 0 || bearer != format!("Bearer jeton-{}", portal.tokens) {
            // Un jeton qu'il ne lit pas : 500, comme le vrai service.
            return reply(
                StatusCode::INTERNAL_SERVER_ERROR,
                "application/json",
                r#"{"status":500,"error":"Internal Server Error"}"#,
            );
        }
        return reply(StatusCode::OK, "application/json", MENUS);
    }
    if uri.path() != format!("{API}/login") {
        return reply(StatusCode::NOT_FOUND, "text/html", "<html>404</html>");
    }
    portal.logins += 1;
    let callback = query(&uri, "callback").unwrap_or_default();
    let entry = format!("{}{API}/login?callback={callback}", portal.base);
    let mut cookie = None;
    // Retour du CAS : le ticket ouvre une session, et le jeton part dans la même réponse.
    if query(&uri, "ticket").as_deref() == Some(CAS_TICKET) {
        portal.sessions += 1;
        cookie = Some(format!(
            "JSESSIONID=s{}; Path=/ent-backend",
            portal.sessions
        ));
    } else if portal.sessions == 0
        || !has_cookie(&headers, &format!("JSESSIONID=s{}", portal.sessions))
    {
        let service: String = url::form_urlencoded::byte_serialize(entry.as_bytes()).collect();
        return common::redirect(&format!("{}login?service={service}", portal.cas));
    }
    let mut response = if portal.no_token {
        reply(
            StatusCode::OK,
            "text/html",
            "<html><body>Bienvenue</body></html>",
        )
    } else {
        portal.tokens += 1;
        reply(
            StatusCode::OK,
            "application/x-javascript",
            &format!("{callback}({{ \"token\" : \"jeton-{}\" }})", portal.tokens),
        )
    };
    if let Some(cookie) = cookie {
        response
            .headers_mut()
            .insert(header::SET_COOKIE, cookie.parse().unwrap());
    }
    response
}

/// Faux service et faux CAS, et l'université qui les désigne.
struct Campus {
    portal: Shared,
    cas: Cas,
    university: ResolvedUniversity,
}

async fn campus() -> Campus {
    let (portal_listener, portal_base) = common::listen().await;
    let (cas_listener, cas_listener_base) = common::listen().await;
    let cas_base = common::cas_base(&cas_listener_base);
    let cas = Cas::default();
    common::spawn_cas(cas_listener, &cas);
    let portal = Arc::new(Mutex::new(Portal {
        cas: cas_base.clone(),
        base: portal_base.clone(),
        ..Portal::default()
    }));
    common::spawn(
        portal_listener,
        Router::new()
            .fallback(portal_handler)
            .with_state(portal.clone()),
    );
    let university = common::university(json!({
        "id": "test",
        "name": "Université de test",
        "sso": { "kind": "cas", "base-url": cas_base },
        "portal": {
            "kind": "esup-portillon",
            "base-url": format!("{portal_base}/"),
            "api-url": format!("{portal_base}{API}/"),
        },
        "services": { "apps": { "provider": "portal" }, "profile": { "provider": "portal" } },
    }));
    Campus {
        portal,
        cas,
        university,
    }
}

impl Campus {
    /// Ouvre une session du service comme le ferait une connexion, et rend son cookie.
    fn portal_cookie(&self) -> StoredCookie {
        let mut portal = self.portal.lock().unwrap();
        portal.sessions += 1;
        common::stored_cookie(
            "JSESSIONID",
            &format!("s{}", portal.sessions),
            "/ent-backend",
        )
    }

    /// Requêtes reçues : (`login`, menus).
    fn requests(&self) -> (u32, u32) {
        let portal = self.portal.lock().unwrap();
        (portal.logins, portal.menus)
    }

    fn token_key(&self) -> String {
        let base = self.portal.lock().unwrap().base.clone();
        format!("esup-portillon.{}", base.trim_start_matches("http://"))
    }
}

fn session(cookies: Vec<StoredCookie>) -> SessionData {
    common::session("test", "connexion", cookies)
}

fn context<'a>(university: &'a ResolvedUniversity, session: &'a mut SessionData) -> Context<'a> {
    common::context(university, session, Utc::now())
}

// Tests

#[tokio::test]
async fn connexion_par_le_service_puis_profil_et_applications() {
    let campus = campus().await;
    let outcome = login(
        &campus.university,
        LoginInput {
            username: CAS_USER,
            password: CAS_PASSWORD,
            establishment: None,
            previous_cookies: Vec::new(),
            now: Utc::now(),
            ttl_secs: 3600,
            net: NetSettings {
                https_only: false,
                user_agent: None,
            },
        },
    )
    .await
    .unwrap();
    let LoginOutcome::SignedIn(mut session) = outcome else {
        panic!("connexion sans second facteur attendue");
    };
    {
        let log = campus.cas.log.lock().unwrap();
        assert_eq!(log.password_posts, 1);
        assert!(
            log.services
                .first()
                .unwrap()
                .ends_with("/ent-backend/ent/login?callback=tonapi")
        );
    }
    assert!(session.cookies.iter().any(|c| c.name == "TGC"));
    assert!(session.cookies.iter().any(|c| c.name == "JSESSIONID"));

    let fetched = profile(&mut context(&campus.university, &mut session))
        .await
        .unwrap();
    assert_eq!(fetched.provider, "esup-portillon");
    assert_eq!(fetched.data.username, "cdemo");
    assert_eq!(fetched.data.display_name.as_deref(), Some("Camille DEMO"));
    assert_eq!(
        fetched.data.email.as_deref(),
        Some("camille.demo@etu.exemple.test")
    );
    // Le jeton est gardé : les applications ne repassent pas par `login`.
    let logins = campus.requests().0;
    assert!(session.tokens.contains_key(&campus.token_key()));

    let fetched = apps(&mut context(&campus.university, &mut session))
        .await
        .unwrap();
    assert_eq!(fetched.provider, "esup-portillon");
    let read: Vec<_> = fetched.data.iter().map(|app| app.id.as_str()).collect();
    assert_eq!(read, ["carte", "emargement", "moodle", "planning", "412"]);
    assert_eq!(campus.requests().0, logins);
    // Un lien relatif part de la racine de la page.
    assert_eq!(
        fetched.data.last().unwrap().url,
        format!("{}/aide/", campus.portal.lock().unwrap().base)
    );
}

#[tokio::test]
async fn avec_la_seule_session_du_service_un_jeton_sans_cas() {
    let campus = campus().await;
    let mut session = session(vec![campus.portal_cookie()]);

    let profile = profile(&mut context(&campus.university, &mut session))
        .await
        .unwrap()
        .data;
    assert_eq!(profile.username, "cdemo");
    assert_eq!(campus.requests(), (1, 1));
    assert!(campus.cas.log.lock().unwrap().services.is_empty());
    assert_eq!(
        session.tokens.get(&campus.token_key()).map(String::as_str),
        Some("jeton-1")
    );
}

#[tokio::test]
async fn jeton_garde_refuse_un_seul_nouvel_essai_par_le_cas() {
    let campus = campus().await;
    let mut session = session(vec![common::tgc()]);
    session
        .tokens
        .insert(campus.token_key(), "jeton-perime".to_owned());

    let fetched = apps(&mut context(&campus.university, &mut session))
        .await
        .unwrap();
    assert_eq!(fetched.data.len(), 5);
    // Menus refusés (500), `login` sans session, retour du CAS avec le ticket, menus.
    assert_eq!(campus.requests(), (2, 2));
    assert_eq!(
        session.tokens.get(&campus.token_key()).map(String::as_str),
        Some("jeton-1")
    );
    let log = campus.cas.log.lock().unwrap();
    assert_eq!(
        (log.services.len(), log.forms, log.password_posts),
        (1, 0, 0)
    );
}

#[tokio::test]
async fn sans_tgc_la_session_est_expiree_sans_nouvel_essai() {
    let campus = campus().await;
    let mut session = session(Vec::new());
    session
        .tokens
        .insert(campus.token_key(), "jeton-perime".to_owned());

    let error = profile(&mut context(&campus.university, &mut session))
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::SessionExpired);
    assert_eq!(campus.requests(), (1, 1));
    // Le jeton refusé n'est pas gardé.
    assert!(!session.tokens.contains_key(&campus.token_key()));
    let log = campus.cas.log.lock().unwrap();
    assert_eq!((log.forms, log.password_posts), (1, 0));
}

#[tokio::test]
async fn jeton_neuf_refuse_session_expiree_sans_boucle() {
    let campus = campus().await;
    let mut session = session(vec![campus.portal_cookie()]);
    campus.portal.lock().unwrap().refuse = true;

    let error = apps(&mut context(&campus.university, &mut session))
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::SessionExpired);
    assert_eq!(campus.requests(), (1, 1));
}

#[tokio::test]
async fn connexion_sans_jeton_dans_la_reponse() {
    let campus = campus().await;
    let mut session = session(vec![campus.portal_cookie()]);
    campus.portal.lock().unwrap().no_token = true;

    let error = apps(&mut context(&campus.university, &mut session))
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::UpstreamChanged);
    assert_eq!(campus.requests(), (1, 0));
}

#[tokio::test]
async fn service_en_panne() {
    let campus = campus().await;
    let mut session = session(vec![campus.portal_cookie(), common::tgc()]);
    campus.portal.lock().unwrap().down = true;

    let error = profile(&mut context(&campus.university, &mut session))
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::ServiceUnavailable);
}
