UPDATE ur_ingest_session_imap_account
SET
    email = anonymize_email(email),
    password = mask(password),
    host = anonymize_name(host),
    created_by = anonymize_name(created_by),
    updated_by = anonymize_name(updated_by),
    deleted_by = anonymize_name(deleted_by);

UPDATE ur_ingest_session_imap_acct_folder
SET
    folder_name = anonymize_name(folder_name),
    created_by = anonymize_name(created_by),
    updated_by = anonymize_name(updated_by),
    deleted_by = anonymize_name(deleted_by);

UPDATE uniform_resource
SET
    uri = mask_phone(uri),
    content_digest = hash(content_digest),
    nature = anonymize_name(nature);

