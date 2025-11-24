-- sql-eval.sql
-- Dynamic SQL evaluation endpoint for surveilr web UI
-- This file is embedded into the binary and can be customized before build

----------------------------------------------------------------------
-- 1. Request validation
----------------------------------------------------------------------
set method = sqlpage.request_method();
set api_token = coalesce(:token, $token);
set expected_token = sqlpage.environment_variable('SURVEILR_SQL_EVAL_TOKEN');
set raw_sql = nullif(sqlpage.request_body(), '');

----------------------------------------------------------------------
-- 2. Error responses for invalid requests
----------------------------------------------------------------------
select 'json' as component,
  json_object('ok', 0, 'reason', 'method_must_be_POST', 'message', 'Only POST requests are allowed') as contents
where $method != 'POST';

select 'json' as component,
  json_object('ok', 0, 'reason', 'unauthorized_or_invalid_token', 'message', 'Valid authentication token required') as contents  
where $method = 'POST' and $expected_token is not null and ($api_token is null or $api_token != $expected_token);

select 'json' as component,
  json_object('ok', 0, 'reason', 'empty_request_body', 'message', 'SQL statement required in request body') as contents
where $method = 'POST' and ($expected_token is null or $api_token = $expected_token) and $raw_sql is null;

----------------------------------------------------------------------
-- 3. Execute valid SQL using eval() function
----------------------------------------------------------------------
select 'json' as component,
  json_object(
    'ok', 1,
    'executed_sql', $raw_sql,
    'result', eval($raw_sql),
    'method', 'sqlean_eval_direct',
    'timestamp', datetime('now')
  ) as contents
where $method = 'POST' 
  and ($expected_token is null or ($api_token is not null and $api_token = $expected_token))
  and $raw_sql is not null;