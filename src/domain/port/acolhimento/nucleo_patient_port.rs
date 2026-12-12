use async_trait::async_trait;
use serde_json::Value;
use uuid::Uuid;

use crate::domain::exception::AcolhimentoException;
use crate::domain::model::messaging::OutboxEvent;
use crate::domain::model::{
    Acolhimento, AnamneseEventoResumo, AnamneseOperation, AnamnesePeriod, NucleoPatient,
    NucleoPatientHistory, NucleoPatientHistoryPage, NucleoPatientStaff, OperationIdentity,
};

#[async_trait]
pub trait NucleoPatientPort: Send + Sync {
    async fn find_by_patient_id(
        &self,
        patient_id: Uuid,
    ) -> Result<Vec<NucleoPatient>, AcolhimentoException>;

    async fn find_by_id(&self, id: Uuid) -> Result<Option<NucleoPatient>, AcolhimentoException>;

    async fn replace_patient_nucleos(
        &self,
        patient_id: Uuid,
        expected_nucleos: &[NucleoPatient],
        expected_staff: &[NucleoPatientStaff],
        entries: Vec<(NucleoPatient, Vec<NucleoPatientStaff>)>,
        outbox_events: Vec<OutboxEvent>,
        operation: &OperationIdentity,
    ) -> Result<Vec<(NucleoPatient, Vec<NucleoPatientStaff>)>, AcolhimentoException>;

    async fn history(
        &self,
        patient_id: Uuid,
        page: u32,
        size: u32,
    ) -> Result<NucleoPatientHistoryPage, AcolhimentoException>;

    async fn history_detail(
        &self,
        patient_id: Uuid,
        nucleo_patient_id: Uuid,
    ) -> Result<Option<NucleoPatientHistory>, AcolhimentoException>;

    async fn save_anamnese(
        &self,
        acolhimento: Acolhimento,
        updates: Vec<(Uuid, Option<Value>)>,
        operation: &OperationIdentity,
    ) -> Result<Acolhimento, AcolhimentoException>;

    async fn change_nucleo_anamnese(
        &self,
        period: AnamnesePeriod,
        operation: AnamneseOperation,
        anamnese: Option<Value>,
        evento_atendimento_id: Option<Option<Uuid>>,
        operation_identity: &OperationIdentity,
    ) -> Result<(), AcolhimentoException>;

    async fn find_anamneses_by_evento(
        &self,
        evento_id: Uuid,
        patient_ids: &[Uuid],
    ) -> Result<Vec<AnamneseEventoResumo>, AcolhimentoException>;

    async fn delete_by_patient_id(
        &self,
        patient_id: Uuid,
        expected_nucleos: &[NucleoPatient],
        expected_staff: &[NucleoPatientStaff],
        outbox_events: Vec<OutboxEvent>,
        operation: &OperationIdentity,
    ) -> Result<(), AcolhimentoException>;
}
