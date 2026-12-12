use crate::application::http::dto::{
    AcolhimentoAnamneseCreateUpdateDto, AcolhimentoAnamneseRetrieveDto, AnamneseDeleteRequestDto,
    AnamneseEventoResumoDto, AnamneseRequestDto, AnamneseRetrieveDto,
};
use crate::domain::exception::AcolhimentoException;
use crate::domain::model::enums::ReasonCode;
use crate::domain::model::{AnamneseOperation, AnamnesePeriod, DelegatedAccess, OperationIdentity};
use crate::infrastructure::controller::dto::SuccessResponseDto;
use crate::infrastructure::controller::extractor::{ApiJson, ApiPath};
use crate::infrastructure::controller::handler::HttpError;
use crate::infrastructure::controller::{ApplicationState, RequestContext};
use crate::infrastructure::programa_agenda::{AgendaAccessError, EventoAgenda};
use crate::infrastructure::security::AuthenticatedUser;
use axum::Extension;
use axum::extract::State;
use axum::http::StatusCode;
use uuid::Uuid;

pub async fn find_by_atendimento(
    State(state): State<ApplicationState>,
    ApiPath(evento_id): ApiPath<Uuid>,
    Extension(context): Extension<RequestContext>,
    Extension(user): Extension<AuthenticatedUser>,
    Extension(access): Extension<DelegatedAccess>,
) -> Result<SuccessResponseDto<Vec<AnamneseEventoResumoDto>>, HttpError> {
    if !user.has_role("ADMINISTRADOR") && !user.has_role("COORDENADOR_ADMIN") {
        return Err(HttpError::new(
            AcolhimentoException::new(ReasonCode::AuthorizationDenied),
            context,
        ));
    }
    let evento = resolve_evento(&state, &access, &context, evento_id).await?;
    let data = state
        .acolhimento_anamnese_service
        .find_anamneses_by_evento(evento_id, &evento.patient_ids())
        .await
        .map_err(|error| HttpError::new(error, context.clone()))?;
    Ok(SuccessResponseDto::new(
        "ANAMNESES_BY_ATENDIMENTO_RETRIEVED",
        context.correlation_id.to_string(),
        "Resumos de anamnese vinculados ao atendimento",
        data,
    ))
}

pub async fn find_by_patient_and_nucleo(
    State(state): State<ApplicationState>,
    ApiPath((patient_id, nucleo_id)): ApiPath<(Uuid, Uuid)>,
    Extension(context): Extension<RequestContext>,
) -> Result<SuccessResponseDto<AnamneseRetrieveDto>, HttpError> {
    let data = state
        .acolhimento_anamnese_service
        .find_by_patient_and_nucleo(patient_id, nucleo_id)
        .await
        .map_err(|error| HttpError::new(error, context.clone()))?;
    Ok(SuccessResponseDto::new(
        "ANAMNESE_RETRIEVED",
        context.correlation_id.to_string(),
        "Anamnese recuperada com sucesso",
        data,
    ))
}

pub async fn create_for_nucleo(
    State(state): State<ApplicationState>,
    ApiPath((patient_id, nucleo_id)): ApiPath<(Uuid, Uuid)>,
    Extension(context): Extension<RequestContext>,
    Extension(operation): Extension<OperationIdentity>,
    Extension(access): Extension<DelegatedAccess>,
    ApiJson(request): ApiJson<AnamneseRequestDto>,
) -> Result<(StatusCode, SuccessResponseDto<()>), HttpError> {
    validate_evento_link(
        &state,
        &access,
        &context,
        patient_id,
        request.payload.evento_atendimento_id.flatten(),
    )
    .await?;
    state
        .acolhimento_anamnese_service
        .change_nucleo_anamnese(
            AnamnesePeriod {
                patient_id,
                nucleo_id,
                nucleo_patient_id: request.payload.nucleo_patient_id,
            },
            AnamneseOperation::Create,
            Some(request.payload.detail),
            request.payload.evento_atendimento_id,
            &operation,
        )
        .await
        .map_err(|error| HttpError::new(error, context.clone()))?;
    Ok((
        StatusCode::CREATED,
        SuccessResponseDto::new(
            "ANAMNESE_CREATED",
            context.correlation_id.to_string(),
            "Anamnese registrada com sucesso",
            (),
        ),
    ))
}

pub async fn update_for_nucleo(
    State(state): State<ApplicationState>,
    ApiPath((patient_id, nucleo_id)): ApiPath<(Uuid, Uuid)>,
    Extension(context): Extension<RequestContext>,
    Extension(operation): Extension<OperationIdentity>,
    Extension(access): Extension<DelegatedAccess>,
    ApiJson(request): ApiJson<AnamneseRequestDto>,
) -> Result<SuccessResponseDto<()>, HttpError> {
    validate_evento_link(
        &state,
        &access,
        &context,
        patient_id,
        request.payload.evento_atendimento_id.flatten(),
    )
    .await?;
    state
        .acolhimento_anamnese_service
        .change_nucleo_anamnese(
            AnamnesePeriod {
                patient_id,
                nucleo_id,
                nucleo_patient_id: request.payload.nucleo_patient_id,
            },
            AnamneseOperation::Update,
            Some(request.payload.detail),
            request.payload.evento_atendimento_id,
            &operation,
        )
        .await
        .map_err(|error| HttpError::new(error, context.clone()))?;
    Ok(SuccessResponseDto::new(
        "ANAMNESE_UPDATED",
        context.correlation_id.to_string(),
        "Anamnese atualizada com sucesso",
        (),
    ))
}

pub async fn delete_for_nucleo(
    State(state): State<ApplicationState>,
    ApiPath((patient_id, nucleo_id)): ApiPath<(Uuid, Uuid)>,
    Extension(context): Extension<RequestContext>,
    Extension(operation): Extension<OperationIdentity>,
    ApiJson(request): ApiJson<AnamneseDeleteRequestDto>,
) -> Result<SuccessResponseDto<()>, HttpError> {
    state
        .acolhimento_anamnese_service
        .change_nucleo_anamnese(
            AnamnesePeriod {
                patient_id,
                nucleo_id,
                nucleo_patient_id: request.payload.nucleo_patient_id,
            },
            AnamneseOperation::Delete,
            None,
            None,
            &operation,
        )
        .await
        .map_err(|error| HttpError::new(error, context.clone()))?;
    Ok(SuccessResponseDto::new(
        "ANAMNESE_DELETED",
        context.correlation_id.to_string(),
        "Anamnese removida com sucesso",
        (),
    ))
}

async fn resolve_evento(
    state: &ApplicationState,
    access: &DelegatedAccess,
    context: &RequestContext,
    evento_id: Uuid,
) -> Result<EventoAgenda, HttpError> {
    let as_http_error = |error| HttpError::new(AcolhimentoException::from(error), context.clone());
    let programa = state
        .programa
        .as_ref()
        .ok_or_else(|| as_http_error(AgendaAccessError::Unavailable))?;
    programa
        .evento(evento_id, access.token(), Some(context.correlation_id))
        .await
        .map_err(as_http_error)
}

async fn validate_evento_link(
    state: &ApplicationState,
    access: &DelegatedAccess,
    context: &RequestContext,
    patient_id: Uuid,
    evento_id: Option<Uuid>,
) -> Result<(), HttpError> {
    if let Some(evento_id) = evento_id {
        let evento = resolve_evento(state, access, context, evento_id).await?;
        if !evento.permits_link(patient_id) {
            return Err(HttpError::new(
                AcolhimentoException::new(ReasonCode::ValidationError),
                context.clone(),
            ));
        }
    }
    Ok(())
}

pub async fn find_by_patient_id(
    State(state): State<ApplicationState>,
    ApiPath(patient_id): ApiPath<Uuid>,
    Extension(context): Extension<RequestContext>,
) -> Result<SuccessResponseDto<AcolhimentoAnamneseRetrieveDto>, HttpError> {
    state
        .acolhimento_anamnese_service
        .find_by_patient_id(patient_id)
        .await
        .map(|data| {
            SuccessResponseDto::new(
                "ACOLHIMENTO_ANAMNESE_RETRIEVED",
                context.correlation_id.to_string(),
                "Anamnese de acolhimento recuperada com sucesso",
                data,
            )
        })
        .map_err(|error| HttpError::new(error, context))
}

pub async fn create(
    State(state): State<ApplicationState>,
    Extension(context): Extension<RequestContext>,
    Extension(operation): Extension<OperationIdentity>,
    ApiJson(dto): ApiJson<AcolhimentoAnamneseCreateUpdateDto>,
) -> Result<SuccessResponseDto<AcolhimentoAnamneseRetrieveDto>, HttpError> {
    state
        .acolhimento_anamnese_service
        .upsert(dto, &operation)
        .await
        .map(|data| {
            SuccessResponseDto::new(
                "ACOLHIMENTO_ANAMNESE_CREATED",
                context.correlation_id.to_string(),
                "Anamnese de acolhimento registrada com sucesso",
                data,
            )
        })
        .map_err(|error| HttpError::new(error, context))
}

pub async fn update(
    State(state): State<ApplicationState>,
    ApiPath(patient_id): ApiPath<Uuid>,
    Extension(context): Extension<RequestContext>,
    Extension(operation): Extension<OperationIdentity>,
    ApiJson(mut dto): ApiJson<AcolhimentoAnamneseCreateUpdateDto>,
) -> Result<SuccessResponseDto<AcolhimentoAnamneseRetrieveDto>, HttpError> {
    dto.patient_id = Some(patient_id);
    state
        .acolhimento_anamnese_service
        .upsert(dto, &operation)
        .await
        .map(|data| {
            SuccessResponseDto::new(
                "ACOLHIMENTO_ANAMNESE_UPDATED",
                context.correlation_id.to_string(),
                "Anamnese de acolhimento atualizada com sucesso",
                data,
            )
        })
        .map_err(|error| HttpError::new(error, context))
}
