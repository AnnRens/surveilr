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

SELECT name, path, size FROM surveilr_udi_dal_dropbox 
    WHERE access_token = 'sl.u.AFhjJmXrUAOSmoVP8BxqhvldzYhk321ZoIl4p9_K81BBcbkw7jWQe2MW3emq8aWhRfKS8-2JCwRs8nFuQKstneWFueeaT_ajp4ee9AoEwiiGkDcfSyCoHvT4q1RHAdqU-TaRXhGS41wlWkGXWYds7Ky1DH3bqt6sUVgUBdm_QRakD-VYMogNhG_x4GoNwJKo7yE9WAAR45oXBaSdakXqxxWYRWE8RszdQ6VDlk3AiPt8155msWgdALmVMN1jwJQh4p8vl8bFwKXVBjU0xJqmgcx3IH7Y3_xptG_hjInhklqT4NloFhTZJjJyfRzj9MNNmIfWUr6xPZDBQLWfIS-CZ4CacK5W_cF1Rcn1A7luVtmvuN90lPrfOuSBNsE01QSeSJg6Q0zvV59ESX3ptI-GvdMD-MerwsVzX2mmvRF38sfT2X_E9xNsBsaL5FIqEGkZcDSr-KIssORQu-lrdbzQZ7ECjUpWAC7lvL3OmJL5cRGLqAfiAt4LPas_i4vhR-3YHt0vokMqlRxv2WlKVHOG64XrPZG3vV0RyhmSJqSqSeEcTRRG6IX4EzRjjSSF0O6r0VyaDVrl4NEPu4YnfDdpw1oeeFAEBZ2M82jLnPHl8fUJKb64n5vXaPl3eXaGq3dhm8AOhwj8CG7O_980VZaiabSqFeh_TUPZ4dd-bdNkEvgA2i8uYhy93PGXBRQlQ47wEVrifC9-5kPv-B3T2tRZGHSuQScFcGZqBPgBSepGA6AQwQHyQ0RGVlRytFzSiMvEY1Bt3T2-rseGiWl9UPzYiXdgigurfo2umTTmBJFihLiRwNUooPigJR904m1vxkepX8V10iR9YXbo5YAHYtmjmcfCCYsVa1GMzTgRYMTU9-a0cbR5NMwpU073vngZs_5Gv2ysDOK602_lvfEb3sfVrbnDFAPJc2uuwglmzBoiCJYW5BsU5QeYah4P48bLkYrl_ORitTbs3_-_a8m-EVEWb5wMfTHbdfaHLGBYTR2lV_sA_EGo_NJhY2H2irPtzgsZhsDRP3-NATpzYeyxKFQ0gJIAMkqrBaFCBZcIZiH11McAqmM1IOQhQJiBjgrjdXZcZ8lBowypFWPxPC0JXTILAswddK5ufEqZB29-kyx04DcJ-vjZ4M1F2nfHd_IZKjG74t_PkM6dc8riokPZypzEpKrPhJwnTvepHWjdAJhYNufOMQXlRIKL_ewwDLyoHhWnDifNxj4JOdSujs6nLv2RcrLCYeIk-RLp5OH4buxECHMrpnfemgi5xSzVaJw4Kh8moEVF0sWL38SastNADix7MGvn' 
    AND path_filter = '/my/folder'