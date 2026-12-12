use chrono::NaiveDateTime;
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub struct NucleoPatient {
    id: Uuid,
    patient_id: Uuid,
    nucleo_id: Uuid,
    anamnese: Option<Value>,
    evento_atendimento_id: Option<Uuid>,
    created_at: Option<NaiveDateTime>,
    updated_at: Option<NaiveDateTime>,
}

impl NucleoPatient {
    pub fn create(patient_id: Uuid, nucleo_id: Uuid) -> Self {
        let now = chrono::Local::now().naive_local();
        Self::restore(
            Uuid::new_v4(),
            patient_id,
            nucleo_id,
            None,
            Some(now),
            Some(now),
        )
    }

    pub fn restore(
        id: Uuid,
        patient_id: Uuid,
        nucleo_id: Uuid,
        anamnese: Option<Value>,
        created_at: Option<NaiveDateTime>,
        updated_at: Option<NaiveDateTime>,
    ) -> Self {
        Self {
            id,
            patient_id,
            nucleo_id,
            anamnese,
            evento_atendimento_id: None,
            created_at,
            updated_at,
        }
    }

    pub fn with_anamnese(&self, anamnese: Option<Value>) -> Self {
        let evento_atendimento_id = anamnese.as_ref().and(self.evento_atendimento_id);
        Self::restore(
            self.id,
            self.patient_id,
            self.nucleo_id,
            anamnese,
            self.created_at,
            Some(chrono::Local::now().naive_local()),
        )
        .with_evento_atendimento(evento_atendimento_id)
    }

    pub fn with_evento_atendimento(mut self, evento_atendimento_id: Option<Uuid>) -> Self {
        self.evento_atendimento_id = evento_atendimento_id;
        self
    }

    pub const fn evento_atendimento_id(&self) -> Option<Uuid> {
        self.evento_atendimento_id
    }

    pub const fn id(&self) -> Uuid {
        self.id
    }

    pub const fn patient_id(&self) -> Uuid {
        self.patient_id
    }

    pub const fn nucleo_id(&self) -> Uuid {
        self.nucleo_id
    }

    pub const fn anamnese(&self) -> Option<&Value> {
        self.anamnese.as_ref()
    }

    pub const fn created_at(&self) -> Option<NaiveDateTime> {
        self.created_at
    }

    pub const fn updated_at(&self) -> Option<NaiveDateTime> {
        self.updated_at
    }
}

pub struct AnamnesePeriod {
    pub patient_id: Uuid,
    pub nucleo_id: Uuid,
    pub nucleo_patient_id: Uuid,
}

pub struct AnamneseEventoResumo {
    pub id: Uuid,
    pub patient_id: Uuid,
    pub nucleo_id: Uuid,
}
