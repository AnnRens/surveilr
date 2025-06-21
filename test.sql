--  INSERT INTO uniform_resource (	
--             uniform_resource_id,	
--             device_id,	
--             ingest_session_id,	
--             ingest_fs_path_id,	
--             uri,	
--             content_digest,	
--             content,	
--             size_bytes,	
--             last_modified_at,	
--             nature,	
--             created_by,	
--             created_at	
--         )	
--         SELECT	
--             ulid(),   	
--             surveilr_device_id(),           	
--             surveilr_ingest_session_id(),   	
--             NULL, -- you can create an ingest_fs_path_id entry              	
--             path AS uri,                   	
--             hex(md5(content)),              	
--             content,                       	
--             size AS size_bytes,             	
--             last_modified AS last_modified_at, 	
--             content_type AS nature,        	
--             'system',                       	
--             CURRENT_TIMESTAMP               	
--         FROM surveilr_udi_dal_fs('/Users/mac/Downloads/resource-surveillance/support/test-fixtures');	

-- SELECT name,size,content_type FROM surveilr_udi_dal_fs('/Users/mac/Downloads/resource-surveillance/support/test-fixtures');	

-- SELECT name, size, content_type 	
-- FROM surveilr_udi_dal_s3('mukbs','endpoint','region','accesskey','secretkey');	

-- SELECT name, size, content_type FROM surveilr_udi_dal_s3();	

-- SELECT name, path, content_type FROM surveilr_udi_dal_dropbox();	

-- SELECT name, path, content_type FROM surveilr_udi_dal_gdrive);	

-- SELECT name, path, size 	
-- FROM surveilr_udi_dal_postgres('postgresql://testuser:testpassword@localhost:5432/testdb','storage_table');	

-- SELECT name, path, size 	
-- FROM surveilr_udi_dal_gdrive 	
-- WHERE access_token = ''	
--   AND path_filter = '/';	
