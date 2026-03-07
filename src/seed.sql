DO $$
DECLARE
    v_tenant_id UUID := uuid_generate_v4();
    v_company_id UUID := uuid_generate_v4();
BEGIN
    INSERT INTO tenants (id, name, alert_email) 
    VALUES (v_tenant_id, 'Cyberdyne Systems', 'soc@cyberdyne.com');

    INSERT INTO target_companies (id, tenant_id, corporate_name, tax_id) 
    VALUES (v_company_id, v_tenant_id, 'Banco do Brasil S.A. (Alvo de Teste)', '00000000000191');

    INSERT INTO compliance_obligations (target_company_id, obligation_type, status, next_verification_due) 
    VALUES (v_company_id, 'FEDERAL_CND', 'PENDING', NOW() - INTERVAL '1 day');
END $$;