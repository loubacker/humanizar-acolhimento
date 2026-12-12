use std::time::Duration;

use serde::Deserialize;
use url::Url;
use uuid::Uuid;

use crate::domain::exception::{AcolhimentoException, TechnicalError};
use crate::domain::model::enums::ReasonCode;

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
