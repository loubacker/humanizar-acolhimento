use std::time::Duration;

use serde::Deserialize;
use url::Url;
use uuid::Uuid;

use crate::domain::exception::{AcolhimentoException, TechnicalError};
use crate::domain::model::enums::ReasonCode;

#[derive(Clone)]
pub(crate) struct ProgramaAgendaClient {
    origin: Url,
    client: reqwest::Client,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum AgendaAccessError {
    Denied,
    Unavailable,
}

impl From<AgendaAccessError> for AcolhimentoException {
    fn from(error: AgendaAccessError) -> Self {
        Self::new(match error {
            AgendaAccessError::Denied => ReasonCode::AuthorizationDenied,
            AgendaAccessError::Unavailable => ReasonCode::IntegrationUnavailable,
        })
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EventoAgenda {
    id: Uuid,
    status: String,
    pacientes: Vec<Participante>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Participante {
    patient_id: Uuid,
    status: String,
}

#[derive(Deserialize)]
struct ProgramaResponse {
    data: EventoAgenda,
}

impl ProgramaAgendaClient {
    pub(crate) fn from_env() -> Result<Option<Self>, TechnicalError> {
        tracing::info!(
            service = "humanizar-acolhimento",
            phase = "startup",
            component = "http_integration",
            dependency = "humanizar-programa",
            outcome = "starting",
            "Inicializando a configuração do Programa para a Agenda"
        );
        let Ok(configured) = std::env::var("PROGRAMA_URL") else {
            tracing::info!(
                service = "humanizar-acolhimento",
                phase = "startup",
                component = "http_integration",
                dependency = "humanizar-programa",
                outcome = "disabled",
                "Integração da Agenda com Programa desabilitada"
            );
            return Ok(None);
        };
        let origin = Url::parse(configured.trim())
            .map_err(|_| TechnicalError::new("PROGRAMA_URL inválida"))?;
        if !matches!(origin.scheme(), "http" | "https")
            || origin.host_str().is_none()
            || !origin.username().is_empty()
            || origin.password().is_some()
            || origin.query().is_some()
            || origin.fragment().is_some()
            || origin.path() != "/"
        {
            return Err(TechnicalError::new(
                "PROGRAMA_URL deve ser uma origem HTTP ou HTTPS",
            ));
        }
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(4))
            .build()
            .map_err(|error| {
                TechnicalError::with_source("Falha ao configurar o cliente Programa", error)
            })?;
        tracing::info!(
            service = "humanizar-acolhimento",
            phase = "startup",
            component = "http_integration",
            dependency = "humanizar-programa",
            outcome = "configured",
            "Cliente HTTP da Agenda configurado"
        );
        Ok(Some(Self { origin, client }))
    }

}

impl EventoAgenda {
    pub(crate) fn patient_ids(&self) -> Vec<Uuid> {
        self.pacientes
            .iter()
            .map(|patient| patient.patient_id)
            .collect()
    }

    pub(crate) fn permits_link(&self, patient_id: Uuid) -> bool {
        self.status != "CANCELADO"
            && self
                .pacientes
                .iter()
                .any(|patient| patient.patient_id == patient_id && patient.status != "CANCELADO")
    }
}
