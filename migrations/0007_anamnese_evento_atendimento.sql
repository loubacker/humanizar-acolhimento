ALTER TABLE public.nucleo_patient
    ADD COLUMN IF NOT EXISTS evento_atendimento_id UUID;

CREATE INDEX IF NOT EXISTS idx_nucleo_patient_evento_atendimento
    ON public.nucleo_patient (evento_atendimento_id, patient_id)
    WHERE evento_atendimento_id IS NOT NULL;
