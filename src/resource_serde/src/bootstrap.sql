-- Bootstrap SQL generated from Drizzle schema and notebook system
-- Generated at: 2026-02-06T19:57:12.715Z

-- Drizzle schema DDL (tables, indexes, constraints)
CREATE TABLE IF NOT EXISTS `assurance_schema` (
	`assurance_schema_id` VARCHAR PRIMARY KEY NOT NULL,
	`assurance_type` text NOT NULL,
	`code` text NOT NULL,
	`code_json` text,
	`governance` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	CONSTRAINT "code_json_check_valid_json" CHECK(json_valid("assurance_schema"."code_json") OR "assurance_schema"."code_json" IS NULL),
	CONSTRAINT "governance_check_valid_json" CHECK(json_valid("assurance_schema"."governance") OR "assurance_schema"."governance" IS NULL)
);
CREATE TABLE IF NOT EXISTS `behavior` (
	`behavior_id` VARCHAR PRIMARY KEY NOT NULL,
	`device_id` text NOT NULL,
	`behavior_name` text NOT NULL,
	`behavior_conf_json` text NOT NULL,
	`assurance_schema_id` text,
	`governance` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	CONSTRAINT "behavior_conf_json_check_valid_json" CHECK(json_valid("behavior"."behavior_conf_json") OR "behavior"."behavior_conf_json" IS NULL),
	CONSTRAINT "governance_check_valid_json" CHECK(json_valid("behavior"."governance") OR "behavior"."governance" IS NULL)
);
CREATE TABLE IF NOT EXISTS `code_notebook_kernel` (
	`code_notebook_kernel_id` VARCHAR PRIMARY KEY NOT NULL,
	`kernel_name` text NOT NULL,
	`description` text,
	`mime_type` text,
	`file_extn` text,
	`elaboration` text,
	`governance` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	CONSTRAINT "elaboration_check_valid_json" CHECK(json_valid("code_notebook_kernel"."elaboration") OR "code_notebook_kernel"."elaboration" IS NULL),
	CONSTRAINT "governance_check_valid_json" CHECK(json_valid("code_notebook_kernel"."governance") OR "code_notebook_kernel"."governance" IS NULL)
);
CREATE TABLE IF NOT EXISTS `code_notebook_cell` (
	`code_notebook_cell_id` VARCHAR PRIMARY KEY NOT NULL,
	`notebook_kernel_id` VARCHAR NOT NULL,
	`notebook_name` text NOT NULL,
	`cell_name` text NOT NULL,
	`cell_governance` text,
	`interpretable_code` text NOT NULL,
	`interpretable_code_hash` text NOT NULL,
	`description` text,
	`arguments` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`notebook_kernel_id`) REFERENCES `code_notebook_kernel`(`code_notebook_kernel_id`) ON UPDATE no action ON DELETE no action,
	CONSTRAINT "cell_governance_check_valid_json" CHECK(json_valid("code_notebook_cell"."cell_governance") OR "code_notebook_cell"."cell_governance" IS NULL),
	CONSTRAINT "arguments_check_valid_json" CHECK(json_valid("code_notebook_cell"."arguments") OR "code_notebook_cell"."arguments" IS NULL)
);
CREATE TABLE IF NOT EXISTS `code_notebook_state` (
	`code_notebook_state_id` VARCHAR PRIMARY KEY NOT NULL,
	`code_notebook_cell_id` VARCHAR NOT NULL,
	`from_state` text NOT NULL,
	`to_state` text NOT NULL,
	`transition_result` text,
	`transition_reason` text,
	`transitioned_at` TIMESTAMPTZ,
	`elaboration` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`code_notebook_cell_id`) REFERENCES `code_notebook_cell`(`code_notebook_cell_id`) ON UPDATE no action ON DELETE no action,
	CONSTRAINT "transition_result_check_valid_json" CHECK(json_valid("code_notebook_state"."transition_result") OR "code_notebook_state"."transition_result" IS NULL),
	CONSTRAINT "elaboration_check_valid_json" CHECK(json_valid("code_notebook_state"."elaboration") OR "code_notebook_state"."elaboration" IS NULL)
);
CREATE TABLE IF NOT EXISTS `device` (
	`device_id` VARCHAR PRIMARY KEY NOT NULL,
	`name` text NOT NULL,
	`state` text NOT NULL,
	`boundary` text NOT NULL,
	`segmentation` text,
	`state_sysinfo` text,
	`elaboration` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	CONSTRAINT "state_check_valid_json" CHECK(json_valid("device"."state") OR "device"."state" IS NULL),
	CONSTRAINT "segmentation_check_valid_json" CHECK(json_valid("device"."segmentation") OR "device"."segmentation" IS NULL),
	CONSTRAINT "state_sysinfo_check_valid_json" CHECK(json_valid("device"."state_sysinfo") OR "device"."state_sysinfo" IS NULL),
	CONSTRAINT "elaboration_check_valid_json" CHECK(json_valid("device"."elaboration") OR "device"."elaboration" IS NULL)
);
CREATE TABLE IF NOT EXISTS `party_type` (
	`party_type_id` ULID PRIMARY KEY NOT NULL,
	`code` text NOT NULL,
	`value` text NOT NULL,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text
);
CREATE TABLE IF NOT EXISTS `party` (
	`party_id` VARCHAR PRIMARY KEY NOT NULL,
	`party_type_id` ULID NOT NULL,
	`party_name` text NOT NULL,
	`elaboration` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`party_type_id`) REFERENCES `party_type`(`party_type_id`) ON UPDATE no action ON DELETE no action
);
CREATE TABLE IF NOT EXISTS `device_party_relationship` (
	`device_party_relationship_id` text PRIMARY KEY NOT NULL,
	`device_id` text NOT NULL,
	`party_id` text NOT NULL,
	`elaboration` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`device_id`) REFERENCES `device`(`device_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`party_id`) REFERENCES `party`(`party_id`) ON UPDATE no action ON DELETE no action,
	CONSTRAINT "elaboration_check_valid_json" CHECK(json_valid("device_party_relationship"."elaboration") OR "device_party_relationship"."elaboration" IS NULL)
);
CREATE TABLE IF NOT EXISTS `gender_type` (
	`gender_type_id` ULID PRIMARY KEY NOT NULL,
	`code` text NOT NULL,
	`value` text NOT NULL,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text
);
CREATE TABLE IF NOT EXISTS `orchestration_nature` (
	`orchestration_nature_id` text PRIMARY KEY NOT NULL,
	`nature` text NOT NULL,
	`elaboration` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text
);
CREATE TABLE IF NOT EXISTS `orchestration_session` (
	`orchestration_session_id` text PRIMARY KEY NOT NULL,
	`device_id` text NOT NULL,
	`orchestration_nature_id` text NOT NULL,
	`version` text NOT NULL,
	`orch_started_at` TIMESTAMPTZ,
	`orch_finished_at` TIMESTAMPTZ,
	`elaboration` text,
	`args_json` text,
	`diagnostics_json` text,
	`diagnostics_md` text,
	FOREIGN KEY (`device_id`) REFERENCES `device`(`device_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`orchestration_nature_id`) REFERENCES `orchestration_nature`(`orchestration_nature_id`) ON UPDATE no action ON DELETE no action,
	CONSTRAINT "elaboration_check_valid_json" CHECK(json_valid("orchestration_session"."elaboration") OR "orchestration_session"."elaboration" IS NULL),
	CONSTRAINT "args_json_check_valid_json" CHECK(json_valid("orchestration_session"."args_json") OR "orchestration_session"."args_json" IS NULL),
	CONSTRAINT "diagnostics_json_check_valid_json" CHECK(json_valid("orchestration_session"."diagnostics_json") OR "orchestration_session"."diagnostics_json" IS NULL)
);
CREATE TABLE IF NOT EXISTS `orchestration_session_entry` (
	`orchestration_session_entry_id` text PRIMARY KEY NOT NULL,
	`session_id` text NOT NULL,
	`ingest_src` text NOT NULL,
	`ingest_table_name` text,
	`elaboration` text,
	FOREIGN KEY (`session_id`) REFERENCES `orchestration_session`(`orchestration_session_id`) ON UPDATE no action ON DELETE no action
);
CREATE TABLE IF NOT EXISTS `orchestration_session_exec` (
	`orchestration_session_exec_id` text PRIMARY KEY NOT NULL,
	`exec_nature` text NOT NULL,
	`session_id` text NOT NULL,
	`session_entry_id` text,
	`parent_exec_id` text,
	`namespace` text,
	`exec_identity` text,
	`exec_code` text NOT NULL,
	`exec_status` integer NOT NULL,
	`input_text` text,
	`exec_error_text` text,
	`output_text` text,
	`output_nature` text,
	`narrative_md` text,
	`elaboration` text,
	FOREIGN KEY (`session_id`) REFERENCES `orchestration_session`(`orchestration_session_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`session_entry_id`) REFERENCES `orchestration_session_entry`(`orchestration_session_entry_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`parent_exec_id`) REFERENCES `orchestration_session_exec`(`orchestration_session_exec_id`) ON UPDATE no action ON DELETE no action
);
CREATE TABLE IF NOT EXISTS `orchestration_session_issue` (
	`orchestration_session_issue_id` numeric PRIMARY KEY NOT NULL,
	`session_id` text NOT NULL,
	`session_entry_id` text,
	`issue_type` text NOT NULL,
	`issue_message` text NOT NULL,
	`issue_row` integer,
	`issue_column` text,
	`invalid_value` text,
	`remediation` text,
	`elaboration` text,
	FOREIGN KEY (`session_id`) REFERENCES `orchestration_session`(`orchestration_session_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`session_entry_id`) REFERENCES `orchestration_session_entry`(`orchestration_session_entry_id`) ON UPDATE no action ON DELETE no action
);
CREATE TABLE IF NOT EXISTS `orchestration_session_issue_relation` (
	`orchestration_session_issue_relation_id` numeric PRIMARY KEY NOT NULL,
	`issue_id_prime` numeric NOT NULL,
	`issue_id_rel` text NOT NULL,
	`relationship_nature` text NOT NULL,
	`elaboration` text,
	FOREIGN KEY (`issue_id_prime`) REFERENCES `orchestration_session_issue`(`orchestration_session_issue_id`) ON UPDATE no action ON DELETE no action
);
CREATE TABLE IF NOT EXISTS `orchestration_session_log` (
	`orchestration_session_log_id` numeric PRIMARY KEY NOT NULL,
	`category` text,
	`parent_exec_id` numeric,
	`content` text NOT NULL,
	`sibling_order` integer,
	`elaboration` text,
	FOREIGN KEY (`parent_exec_id`) REFERENCES `orchestration_session_log`(`orchestration_session_log_id`) ON UPDATE no action ON DELETE no action
);
CREATE TABLE IF NOT EXISTS `orchestration_session_state` (
	`orchestration_session_state_id` text PRIMARY KEY NOT NULL,
	`session_id` text NOT NULL,
	`session_entry_id` text,
	`from_state` text NOT NULL,
	`to_state` text NOT NULL,
	`transition_result` text,
	`transition_reason` text,
	`transitioned_at` TIMESTAMPTZ,
	`elaboration` text,
	FOREIGN KEY (`session_id`) REFERENCES `orchestration_session`(`orchestration_session_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`session_entry_id`) REFERENCES `orchestration_session_entry`(`orchestration_session_entry_id`) ON UPDATE no action ON DELETE no action
);
CREATE TABLE IF NOT EXISTS `organization` (
	`organization_id` ULID PRIMARY KEY NOT NULL,
	`party_id` text NOT NULL,
	`name` text NOT NULL,
	`alias` text,
	`description` text,
	`license` text NOT NULL,
	`federal_tax_id_num` text,
	`registration_date` DATE NOT NULL,
	`elaboration` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`party_id`) REFERENCES `party`(`party_id`) ON UPDATE no action ON DELETE no action,
	CONSTRAINT "elaboration_check_valid_json" CHECK(json_valid("organization"."elaboration") OR "organization"."elaboration" IS NULL)
);
CREATE TABLE IF NOT EXISTS `organization_role_type` (
	`organization_role_type_id` ULID PRIMARY KEY NOT NULL,
	`code` text NOT NULL,
	`value` text NOT NULL,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text
);
CREATE TABLE IF NOT EXISTS `organization_role` (
	`organization_role_id` text PRIMARY KEY NOT NULL,
	`person_id` text NOT NULL,
	`organization_id` text NOT NULL,
	`organization_role_type_id` ULID NOT NULL,
	`elaboration` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`person_id`) REFERENCES `party`(`party_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`organization_id`) REFERENCES `party`(`party_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`organization_role_type_id`) REFERENCES `organization_role_type`(`organization_role_type_id`) ON UPDATE no action ON DELETE no action,
	CONSTRAINT "elaboration_check_valid_json" CHECK(json_valid("organization_role"."elaboration") OR "organization_role"."elaboration" IS NULL)
);
CREATE TABLE IF NOT EXISTS `osquery_policy` (
	`osquery_policy_id` text PRIMARY KEY NOT NULL,
	`policy_group` text,
	`policy_name` text NOT NULL,
	`osquery_code` text NOT NULL,
	`policy_description` text NOT NULL,
	`policy_pass_label` text DEFAULT 'Pass' NOT NULL,
	`policy_fail_label` text DEFAULT 'Fail' NOT NULL,
	`policy_pass_remarks` text,
	`policy_fail_remarks` text,
	`osquery_platforms` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text
);
CREATE TABLE IF NOT EXISTS `party_relation_type` (
	`party_relation_type_id` text PRIMARY KEY NOT NULL,
	`code` text NOT NULL,
	`value` text NOT NULL,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text
);
CREATE TABLE IF NOT EXISTS `party_relation` (
	`party_relation_id` VARCHAR PRIMARY KEY NOT NULL,
	`party_id` text NOT NULL,
	`related_party_id` text NOT NULL,
	`relation_type_id` text NOT NULL,
	`elaboration` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`party_id`) REFERENCES `party`(`party_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`related_party_id`) REFERENCES `party`(`party_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`relation_type_id`) REFERENCES `party_relation_type`(`party_relation_type_id`) ON UPDATE no action ON DELETE no action,
	CONSTRAINT "elaboration_check_valid_json" CHECK(json_valid("party_relation"."elaboration") OR "party_relation"."elaboration" IS NULL)
);
CREATE TABLE IF NOT EXISTS `person_type` (
	`person_type_id` ULID PRIMARY KEY NOT NULL,
	`code` text NOT NULL,
	`value` text NOT NULL,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text
);
CREATE TABLE IF NOT EXISTS `sex_type` (
	`sex_type_id` ULID PRIMARY KEY NOT NULL,
	`code` text NOT NULL,
	`value` text NOT NULL,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text
);
CREATE TABLE IF NOT EXISTS `person` (
	`person_id` ULID PRIMARY KEY NOT NULL,
	`party_id` text NOT NULL,
	`person_type_id` ULID NOT NULL,
	`person_first_name` text NOT NULL,
	`person_middle_name` text,
	`person_last_name` text NOT NULL,
	`previous_name` text,
	`honorific_prefix` text,
	`honorific_suffix` text,
	`gender_id` ULID NOT NULL,
	`sex_id` ULID NOT NULL,
	`elaboration` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`party_id`) REFERENCES `party`(`party_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`person_type_id`) REFERENCES `person_type`(`person_type_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`gender_id`) REFERENCES `gender_type`(`gender_type_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`sex_id`) REFERENCES `sex_type`(`sex_type_id`) ON UPDATE no action ON DELETE no action,
	CONSTRAINT "elaboration_check_valid_json" CHECK(json_valid("person"."elaboration") OR "person"."elaboration" IS NULL)
);
CREATE TABLE IF NOT EXISTS `sqlean_define` (
	`name` text PRIMARY KEY NOT NULL,
	`type` text,
	`body` text
);
CREATE TABLE IF NOT EXISTS `sqlpage_aide_navigation` (
	`path` text NOT NULL,
	`caption` text NOT NULL,
	`namespace` text NOT NULL,
	`parent_path` text,
	`sibling_order` integer,
	`url` text,
	`title` text,
	`abbreviated_caption` text,
	`description` text,
	`elaboration` text
);
CREATE TABLE IF NOT EXISTS `sqlpage_files` (
	`path` text PRIMARY KEY NOT NULL,
	`contents` text NOT NULL,
	`last_modified` numeric DEFAULT (CURRENT_TIMESTAMP)
);
CREATE TABLE IF NOT EXISTS `surveilr_function_doc` (
	`name` text PRIMARY KEY NOT NULL,
	`description` text,
	`parameters` text,
	`return_type` text,
	`version` text,
	CONSTRAINT "parameters_check_valid_json" CHECK(json_valid("surveilr_function_doc"."parameters") OR "surveilr_function_doc"."parameters" IS NULL)
);
CREATE TABLE IF NOT EXISTS `surveilr_osquery_ms_node` (
	`surveilr_osquery_ms_node_id` text PRIMARY KEY NOT NULL,
	`node_key` text NOT NULL,
	`host_identifier` text NOT NULL,
	`tls_cert_subject` text,
	`os_version` text NOT NULL,
	`platform` text NOT NULL,
	`last_seen` numeric NOT NULL,
	`status` text DEFAULT 'active' NOT NULL,
	`osquery_version` text,
	`osquery_build_platform` text NOT NULL,
	`device_id` text NOT NULL,
	`behavior_id` text,
	`accelerate` integer DEFAULT 60 NOT NULL,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`device_id`) REFERENCES `device`(`device_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`behavior_id`) REFERENCES `behavior`(`behavior_id`) ON UPDATE no action ON DELETE no action
);
CREATE TABLE IF NOT EXISTS `surveilr_osquery_ms_carve` (
	`surveilr_osquery_ms_carve_id` text PRIMARY KEY NOT NULL,
	`node_key` text NOT NULL,
	`session_id` text NOT NULL,
	`carve_guid` text NOT NULL,
	`carve_size` integer NOT NULL,
	`block_count` integer NOT NULL,
	`block_size` integer NOT NULL,
	`received_blocks` integer DEFAULT 0 NOT NULL,
	`carve_path` text,
	`status` text NOT NULL,
	`start_time` numeric NOT NULL,
	`completion_time` numeric,
	`elaboration` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`node_key`) REFERENCES `surveilr_osquery_ms_node`(`node_key`) ON UPDATE no action ON DELETE no action
);
CREATE TABLE IF NOT EXISTS `surveilr_osquery_ms_carved_extracted_file` (
	`surveilr_osquery_ms_carved_extracted_file_id` text PRIMARY KEY NOT NULL,
	`carve_guid` text NOT NULL,
	`path` text NOT NULL,
	`size_bytes` integer NOT NULL,
	`content_digest` text NOT NULL,
	`nature` text,
	`extracted_at` TIMESTAMPTZ NOT NULL,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`carve_guid`) REFERENCES `surveilr_osquery_ms_carve`(`carve_guid`) ON UPDATE no action ON DELETE no action
);
CREATE TABLE IF NOT EXISTS `surveilr_osquery_ms_distributed_query` (
	`query_id` text PRIMARY KEY NOT NULL,
	`node_key` text NOT NULL,
	`query_name` text NOT NULL,
	`query_sql` text NOT NULL,
	`discovery_query` text,
	`status` text NOT NULL,
	`elaboration` text,
	`interval` integer NOT NULL,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`node_key`) REFERENCES `surveilr_osquery_ms_node`(`node_key`) ON UPDATE no action ON DELETE no action
);
CREATE TABLE IF NOT EXISTS `surveilr_osquery_ms_distributed_result` (
	`surveilr_osquery_ms_distributed_result_id` text PRIMARY KEY NOT NULL,
	`query_id` text NOT NULL,
	`node_key` text NOT NULL,
	`results` text NOT NULL,
	`status_code` integer NOT NULL,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`query_id`) REFERENCES `surveilr_osquery_ms_distributed_query`(`query_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`node_key`) REFERENCES `surveilr_osquery_ms_node`(`node_key`) ON UPDATE no action ON DELETE no action
);
CREATE TABLE IF NOT EXISTS `surveilr_snmp_device` (
	`surveilr_snmp_device_id` text PRIMARY KEY NOT NULL,
	`device_key` text NOT NULL,
	`snmp_host` text NOT NULL,
	`snmp_port` integer DEFAULT 161 NOT NULL,
	`snmp_community` text NOT NULL,
	`snmp_version` text DEFAULT '2c' NOT NULL,
	`snmp_timeout` integer DEFAULT 5 NOT NULL,
	`snmp_retries` integer DEFAULT 3 NOT NULL,
	`device_type` text,
	`device_description` text,
	`last_seen` numeric NOT NULL,
	`status` text DEFAULT 'active' NOT NULL,
	`device_id` text NOT NULL,
	`behavior_id` text,
	`elaboration` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`device_id`) REFERENCES `device`(`device_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`behavior_id`) REFERENCES `behavior`(`behavior_id`) ON UPDATE no action ON DELETE no action,
	CONSTRAINT "elaboration_check_valid_json" CHECK(json_valid("surveilr_snmp_device"."elaboration") OR "surveilr_snmp_device"."elaboration" IS NULL)
);
CREATE TABLE IF NOT EXISTS `surveilr_snmp_collection` (
	`surveilr_snmp_collection_id` text PRIMARY KEY NOT NULL,
	`device_key` text NOT NULL,
	`oid` text NOT NULL,
	`oid_value` text NOT NULL,
	`oid_type` text NOT NULL,
	`collected_at` TIMESTAMPTZ NOT NULL,
	`elaboration` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`device_key`) REFERENCES `surveilr_snmp_device`(`device_key`) ON UPDATE no action ON DELETE no action,
	CONSTRAINT "elaboration_check_valid_json" CHECK(json_valid("surveilr_snmp_collection"."elaboration") OR "surveilr_snmp_collection"."elaboration" IS NULL)
);
CREATE TABLE IF NOT EXISTS `surveilr_table_size` (
	`table_name` text PRIMARY KEY NOT NULL,
	`table_size_mb` real
);
CREATE TABLE IF NOT EXISTS `ur_ingest_session` (
	`ur_ingest_session_id` text PRIMARY KEY NOT NULL,
	`device_id` text NOT NULL,
	`behavior_id` text,
	`behavior_json` text,
	`ingest_started_at` TIMESTAMPTZ NOT NULL,
	`ingest_finished_at` TIMESTAMPTZ,
	`session_agent` text NOT NULL,
	`elaboration` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`device_id`) REFERENCES `device`(`device_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`behavior_id`) REFERENCES `behavior`(`behavior_id`) ON UPDATE no action ON DELETE no action,
	CONSTRAINT "behavior_json_check_valid_json" CHECK(json_valid("ur_ingest_session"."behavior_json") OR "ur_ingest_session"."behavior_json" IS NULL),
	CONSTRAINT "session_agent_check_valid_json" CHECK(json_valid("ur_ingest_session"."session_agent") OR "ur_ingest_session"."session_agent" IS NULL),
	CONSTRAINT "elaboration_check_valid_json" CHECK(json_valid("ur_ingest_session"."elaboration") OR "ur_ingest_session"."elaboration" IS NULL)
);
CREATE TABLE IF NOT EXISTS `ur_ingest_session_fs_path` (
	`ur_ingest_session_fs_path_id` text PRIMARY KEY NOT NULL,
	`ingest_session_id` text NOT NULL,
	`root_path` text NOT NULL,
	`include_glob_patterns` TEXT[],
	`exclude_glob_patterns` TEXT[],
	`elaboration` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`ingest_session_id`) REFERENCES `ur_ingest_session`(`ur_ingest_session_id`) ON UPDATE no action ON DELETE no action,
	CONSTRAINT "elaboration_check_valid_json" CHECK(json_valid("ur_ingest_session_fs_path"."elaboration") OR "ur_ingest_session_fs_path"."elaboration" IS NULL)
);
CREATE TABLE IF NOT EXISTS `ur_ingest_session_imap_account` (
	`ur_ingest_session_imap_account_id` text PRIMARY KEY NOT NULL,
	`ingest_session_id` text NOT NULL,
	`email` text,
	`password` text,
	`host` text,
	`elaboration` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`ingest_session_id`) REFERENCES `ur_ingest_session`(`ur_ingest_session_id`) ON UPDATE no action ON DELETE no action
);
CREATE TABLE IF NOT EXISTS `ur_ingest_session_imap_acct_folder` (
	`ur_ingest_session_imap_acct_folder_id` text PRIMARY KEY NOT NULL,
	`ingest_session_id` text NOT NULL,
	`ingest_account_id` text NOT NULL,
	`folder_name` text NOT NULL,
	`include_senders` TEXT[],
	`exclude_senders` TEXT[],
	`elaboration` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`ingest_session_id`) REFERENCES `ur_ingest_session`(`ur_ingest_session_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`ingest_account_id`) REFERENCES `ur_ingest_session_imap_account`(`ur_ingest_session_imap_account_id`) ON UPDATE no action ON DELETE no action
);
CREATE TABLE IF NOT EXISTS `ur_ingest_session_imap_acct_folder_message` (
	`ur_ingest_session_imap_acct_folder_message_id` text PRIMARY KEY NOT NULL,
	`ingest_session_id` text NOT NULL,
	`ingest_imap_acct_folder_id` text NOT NULL,
	`message` text NOT NULL,
	`message_id` text NOT NULL,
	`subject` text NOT NULL,
	`from` text NOT NULL,
	`cc` text NOT NULL,
	`bcc` text NOT NULL,
	`status` TEXT[] NOT NULL,
	`date` DATE,
	`email_references` text NOT NULL,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`ingest_session_id`) REFERENCES `ur_ingest_session`(`ur_ingest_session_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`ingest_imap_acct_folder_id`) REFERENCES `ur_ingest_session_imap_acct_folder`(`ur_ingest_session_imap_acct_folder_id`) ON UPDATE no action ON DELETE no action,
	CONSTRAINT "cc_check_valid_json" CHECK(json_valid("ur_ingest_session_imap_acct_folder_message"."cc") OR "ur_ingest_session_imap_acct_folder_message"."cc" IS NULL),
	CONSTRAINT "bcc_check_valid_json" CHECK(json_valid("ur_ingest_session_imap_acct_folder_message"."bcc") OR "ur_ingest_session_imap_acct_folder_message"."bcc" IS NULL),
	CONSTRAINT "email_references_check_valid_json" CHECK(json_valid("ur_ingest_session_imap_acct_folder_message"."email_references") OR "ur_ingest_session_imap_acct_folder_message"."email_references" IS NULL)
);
CREATE TABLE IF NOT EXISTS `uniform_resource` (
	`uniform_resource_id` text PRIMARY KEY NOT NULL,
	`device_id` text NOT NULL,
	`ingest_session_id` text NOT NULL,
	`ingest_fs_path_id` text,
	`ingest_session_imap_acct_folder_message` text,
	`uri` text NOT NULL,
	`content_digest` text NOT NULL,
	`content` blob,
	`nature` text,
	`size_bytes` integer,
	`last_modified_at` TIMESTAMPTZ,
	`content_fm_body_attrs` text,
	`frontmatter` text,
	`elaboration` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`device_id`) REFERENCES `device`(`device_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`ingest_session_id`) REFERENCES `ur_ingest_session`(`ur_ingest_session_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`ingest_fs_path_id`) REFERENCES `ur_ingest_session_fs_path`(`ur_ingest_session_fs_path_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`ingest_session_imap_acct_folder_message`) REFERENCES `ur_ingest_session_imap_acct_folder_message`(`ur_ingest_session_imap_acct_folder_message_id`) ON UPDATE no action ON DELETE no action,
	CONSTRAINT "content_fm_body_attrs_check_valid_json" CHECK(json_valid("uniform_resource"."content_fm_body_attrs") OR "uniform_resource"."content_fm_body_attrs" IS NULL),
	CONSTRAINT "frontmatter_check_valid_json" CHECK(json_valid("uniform_resource"."frontmatter") OR "uniform_resource"."frontmatter" IS NULL),
	CONSTRAINT "elaboration_check_valid_json" CHECK(json_valid("uniform_resource"."elaboration") OR "uniform_resource"."elaboration" IS NULL)
);
CREATE TABLE IF NOT EXISTS `uniform_resource_graph` (
	`name` text PRIMARY KEY NOT NULL,
	`elaboration` text
);
CREATE TABLE IF NOT EXISTS `uniform_resource_edge` (
	`graph_name` text NOT NULL,
	`nature` text NOT NULL,
	`node_id` text NOT NULL,
	`uniform_resource_id` text NOT NULL,
	`elaboration` text,
	FOREIGN KEY (`graph_name`) REFERENCES `uniform_resource_graph`(`name`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`uniform_resource_id`) REFERENCES `uniform_resource`(`uniform_resource_id`) ON UPDATE no action ON DELETE no action
);
CREATE TABLE IF NOT EXISTS `uniform_resource_transform` (
	`uniform_resource_transform_id` text PRIMARY KEY NOT NULL,
	`uniform_resource_id` text NOT NULL,
	`uri` text NOT NULL,
	`content_digest` text NOT NULL,
	`content` text,
	`nature` text,
	`size_bytes` integer,
	`elaboration` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`uniform_resource_id`) REFERENCES `uniform_resource`(`uniform_resource_id`) ON UPDATE no action ON DELETE no action,
	CONSTRAINT "elaboration_check_valid_json" CHECK(json_valid("uniform_resource_transform"."elaboration") OR "uniform_resource_transform"."elaboration" IS NULL)
);
CREATE TABLE IF NOT EXISTS `ur_ingest_resource_path_match_rule` (
	`ur_ingest_resource_path_match_rule_id` text PRIMARY KEY NOT NULL,
	`namespace` text NOT NULL,
	`regex` text NOT NULL,
	`flags` text NOT NULL,
	`nature` text,
	`priority` text,
	`description` text,
	`include_glob_patterns` TEXT[],
	`exclude_glob_patterns` TEXT[],
	`elaboration` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	CONSTRAINT "elaboration_check_valid_json" CHECK(json_valid("ur_ingest_resource_path_match_rule"."elaboration") OR "ur_ingest_resource_path_match_rule"."elaboration" IS NULL)
);
CREATE TABLE IF NOT EXISTS `ur_ingest_resource_path_rewrite_rule` (
	`ur_ingest_resource_path_rewrite_rule_id` text PRIMARY KEY NOT NULL,
	`namespace` text NOT NULL,
	`regex` text NOT NULL,
	`replace` text NOT NULL,
	`priority` text,
	`description` text,
	`elaboration` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	CONSTRAINT "elaboration_check_valid_json" CHECK(json_valid("ur_ingest_resource_path_rewrite_rule"."elaboration") OR "ur_ingest_resource_path_rewrite_rule"."elaboration" IS NULL)
);
CREATE TABLE IF NOT EXISTS `ur_ingest_session_attachment` (
	`ur_ingest_session_attachment_id` text PRIMARY KEY NOT NULL,
	`uniform_resource_id` text,
	`name` text,
	`uri` text NOT NULL,
	`content` blob,
	`nature` text,
	`size` integer,
	`checksum` text,
	`elaboration` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`uniform_resource_id`) REFERENCES `uniform_resource`(`uniform_resource_id`) ON UPDATE no action ON DELETE no action
);
CREATE TABLE IF NOT EXISTS `ur_ingest_session_fs_path_entry` (
	`ur_ingest_session_fs_path_entry_id` text PRIMARY KEY NOT NULL,
	`ingest_session_id` text NOT NULL,
	`ingest_fs_path_id` text NOT NULL,
	`uniform_resource_id` text,
	`file_path_abs` text NOT NULL,
	`file_path_rel_parent` text NOT NULL,
	`file_path_rel` text NOT NULL,
	`file_basename` text NOT NULL,
	`file_extn` text,
	`captured_executable` text,
	`ur_status` text,
	`ur_diagnostics` text,
	`ur_transformations` text,
	`elaboration` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`ingest_session_id`) REFERENCES `ur_ingest_session`(`ur_ingest_session_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`ingest_fs_path_id`) REFERENCES `ur_ingest_session_fs_path`(`ur_ingest_session_fs_path_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`uniform_resource_id`) REFERENCES `uniform_resource`(`uniform_resource_id`) ON UPDATE no action ON DELETE no action,
	CONSTRAINT "captured_executable_check_valid_json" CHECK(json_valid("ur_ingest_session_fs_path_entry"."captured_executable") OR "ur_ingest_session_fs_path_entry"."captured_executable" IS NULL),
	CONSTRAINT "ur_diagnostics_check_valid_json" CHECK(json_valid("ur_ingest_session_fs_path_entry"."ur_diagnostics") OR "ur_ingest_session_fs_path_entry"."ur_diagnostics" IS NULL),
	CONSTRAINT "ur_transformations_check_valid_json" CHECK(json_valid("ur_ingest_session_fs_path_entry"."ur_transformations") OR "ur_ingest_session_fs_path_entry"."ur_transformations" IS NULL),
	CONSTRAINT "elaboration_check_valid_json" CHECK(json_valid("ur_ingest_session_fs_path_entry"."elaboration") OR "ur_ingest_session_fs_path_entry"."elaboration" IS NULL)
);
CREATE TABLE IF NOT EXISTS `ur_ingest_session_osquery_ms_log` (
	`ur_ingest_session_osquery_ms_log_id` text PRIMARY KEY NOT NULL,
	`node_key` text NOT NULL,
	`log_type` text NOT NULL,
	`log_data` text NOT NULL,
	`applied_jq_filters` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`node_key`) REFERENCES `surveilr_osquery_ms_node`(`node_key`) ON UPDATE no action ON DELETE no action
);
CREATE TABLE IF NOT EXISTS `ur_ingest_session_task` (
	`ur_ingest_session_task_id` text PRIMARY KEY NOT NULL,
	`ingest_session_id` text NOT NULL,
	`uniform_resource_id` text,
	`captured_executable` text NOT NULL,
	`ur_status` text,
	`ur_diagnostics` text,
	`ur_transformations` text,
	`elaboration` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`ingest_session_id`) REFERENCES `ur_ingest_session`(`ur_ingest_session_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`uniform_resource_id`) REFERENCES `uniform_resource`(`uniform_resource_id`) ON UPDATE no action ON DELETE no action,
	CONSTRAINT "captured_executable_check_valid_json" CHECK(json_valid("ur_ingest_session_task"."captured_executable") OR "ur_ingest_session_task"."captured_executable" IS NULL),
	CONSTRAINT "ur_diagnostics_check_valid_json" CHECK(json_valid("ur_ingest_session_task"."ur_diagnostics") OR "ur_ingest_session_task"."ur_diagnostics" IS NULL),
	CONSTRAINT "ur_transformations_check_valid_json" CHECK(json_valid("ur_ingest_session_task"."ur_transformations") OR "ur_ingest_session_task"."ur_transformations" IS NULL),
	CONSTRAINT "elaboration_check_valid_json" CHECK(json_valid("ur_ingest_session_task"."elaboration") OR "ur_ingest_session_task"."elaboration" IS NULL)
);
CREATE TABLE IF NOT EXISTS `ur_ingest_session_udi_pgp_sql` (
	`ur_ingest_session_udi_pgp_sql_id` text PRIMARY KEY NOT NULL,
	`sql` text NOT NULL,
	`nature` text NOT NULL,
	`content` blob,
	`behaviour` text,
	`query_error` text,
	`uniform_resource_id` text,
	`ingest_session_id` text,
	`created_at` TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
	`created_by` text DEFAULT 'UNKNOWN',
	`updated_at` TIMESTAMPTZ,
	`updated_by` text,
	`deleted_at` TIMESTAMPTZ,
	`deleted_by` text,
	`activity_log` text,
	FOREIGN KEY (`uniform_resource_id`) REFERENCES `uniform_resource`(`uniform_resource_id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`ingest_session_id`) REFERENCES `ur_ingest_session`(`ur_ingest_session_id`) ON UPDATE no action ON DELETE no action,
	CONSTRAINT "behaviour_check_valid_json" CHECK(json_valid("ur_ingest_session_udi_pgp_sql"."behaviour") OR "ur_ingest_session_udi_pgp_sql"."behaviour" IS NULL)
);
CREATE UNIQUE INDEX IF NOT EXISTS `behavior_device_id_behavior_name_unique` ON `behavior` (`device_id`,`behavior_name`);
CREATE UNIQUE INDEX IF NOT EXISTS `code_notebook_cell_notebook_name_cell_name_interpretable_code_hash_unique` ON `code_notebook_cell` (`notebook_name`,`cell_name`,`interpretable_code_hash`);
CREATE UNIQUE INDEX IF NOT EXISTS `code_notebook_kernel_kernel_name_unique` ON `code_notebook_kernel` (`kernel_name`);
CREATE UNIQUE INDEX IF NOT EXISTS `code_notebook_state_code_notebook_cell_id_from_state_to_state_unique` ON `code_notebook_state` (`code_notebook_cell_id`,`from_state`,`to_state`);
CREATE INDEX IF NOT EXISTS `idx_device__name__state` ON `device` (`name`,`state`);
CREATE UNIQUE INDEX IF NOT EXISTS `device_name_state_boundary_unique` ON `device` (`name`,`state`,`boundary`);
CREATE INDEX IF NOT EXISTS `idx_device_party_relationship__device_id__party_id` ON `device_party_relationship` (`device_id`,`party_id`);
CREATE UNIQUE INDEX IF NOT EXISTS `device_party_relationship_device_id_party_id_unique` ON `device_party_relationship` (`device_id`,`party_id`);
CREATE UNIQUE INDEX IF NOT EXISTS `gender_type_code_unique` ON `gender_type` (`code`);
CREATE INDEX IF NOT EXISTS `idx_orchestration_nature__orchestration_nature_id__nature` ON `orchestration_nature` (`orchestration_nature_id`,`nature`);
CREATE UNIQUE INDEX IF NOT EXISTS `orchestration_nature_orchestration_nature_id_nature_unique` ON `orchestration_nature` (`orchestration_nature_id`,`nature`);
CREATE UNIQUE INDEX IF NOT EXISTS `orchestration_session_state_orchestration_session_state_id_from_state_to_state_unique` ON `orchestration_session_state` (`orchestration_session_state_id`,`from_state`,`to_state`);
CREATE INDEX IF NOT EXISTS `idx_organization_role__person_id__organization_id__organization_role_type_id` ON `organization_role` (`person_id`,`organization_id`,`organization_role_type_id`);
CREATE UNIQUE INDEX IF NOT EXISTS `organization_role_person_id_organization_id_organization_role_type_id_unique` ON `organization_role` (`person_id`,`organization_id`,`organization_role_type_id`);
CREATE UNIQUE INDEX IF NOT EXISTS `organization_role_type_code_unique` ON `organization_role_type` (`code`);
CREATE UNIQUE INDEX IF NOT EXISTS `osquery_policy_policy_name_osquery_code_unique` ON `osquery_policy` (`policy_name`,`osquery_code`);
CREATE INDEX IF NOT EXISTS `idx_party__party_type_id__party_name` ON `party` (`party_type_id`,`party_name`);
CREATE INDEX IF NOT EXISTS `idx_party_relation__party_id__related_party_id__relation_type_id` ON `party_relation` (`party_id`,`related_party_id`,`relation_type_id`);
CREATE UNIQUE INDEX IF NOT EXISTS `party_relation_party_id_related_party_id_relation_type_id_unique` ON `party_relation` (`party_id`,`related_party_id`,`relation_type_id`);
CREATE UNIQUE INDEX IF NOT EXISTS `party_relation_type_code_unique` ON `party_relation_type` (`code`);
CREATE UNIQUE INDEX IF NOT EXISTS `unq_party_type_code` ON `party_type` (`code`);
CREATE UNIQUE INDEX IF NOT EXISTS `person_type_code_unique` ON `person_type` (`code`);
CREATE UNIQUE INDEX IF NOT EXISTS `sex_type_code_unique` ON `sex_type` (`code`);
CREATE UNIQUE INDEX IF NOT EXISTS `unq_ns_path` ON `sqlpage_aide_navigation` (`namespace`,`parent_path`,`path`);
CREATE UNIQUE INDEX IF NOT EXISTS `surveilr_osquery_ms_carve_session_id_unique` ON `surveilr_osquery_ms_carve` (`session_id`);
CREATE UNIQUE INDEX IF NOT EXISTS `surveilr_osquery_ms_carve_carve_guid_unique` ON `surveilr_osquery_ms_carve` (`carve_guid`);
CREATE INDEX IF NOT EXISTS `idx_surveilr_osquery_ms_carved_extracted_file__path__carve_guid` ON `surveilr_osquery_ms_carved_extracted_file` (`path`,`carve_guid`);
CREATE INDEX IF NOT EXISTS `idx_surveilr_osquery_ms_node__node_key` ON `surveilr_osquery_ms_node` (`node_key`);
CREATE UNIQUE INDEX IF NOT EXISTS `surveilr_osquery_ms_node_host_identifier_os_version_unique` ON `surveilr_osquery_ms_node` (`host_identifier`,`os_version`);
CREATE UNIQUE INDEX IF NOT EXISTS `surveilr_osquery_ms_node_node_key_unique` ON `surveilr_osquery_ms_node` (`node_key`);
CREATE INDEX IF NOT EXISTS `idx_surveilr_snmp_collection__device_key__oid` ON `surveilr_snmp_collection` (`device_key`,`oid`);
CREATE INDEX IF NOT EXISTS `idx_surveilr_snmp_collection__collected_at` ON `surveilr_snmp_collection` (`collected_at`);
CREATE INDEX IF NOT EXISTS `idx_surveilr_snmp_device__device_key` ON `surveilr_snmp_device` (`device_key`);
CREATE UNIQUE INDEX IF NOT EXISTS `surveilr_snmp_device_snmp_host_snmp_port_unique` ON `surveilr_snmp_device` (`snmp_host`,`snmp_port`);
CREATE UNIQUE INDEX IF NOT EXISTS `surveilr_snmp_device_device_key_unique` ON `surveilr_snmp_device` (`device_key`);
CREATE INDEX IF NOT EXISTS `idx_uniform_resource__device_id__uri` ON `uniform_resource` (`device_id`,`uri`);
CREATE UNIQUE INDEX IF NOT EXISTS `uniform_resource_device_id_content_digest_uri_size_bytes_unique` ON `uniform_resource` (`device_id`,`content_digest`,`uri`,`size_bytes`);
CREATE INDEX IF NOT EXISTS `idx_uniform_resource_edge__uniform_resource_id` ON `uniform_resource_edge` (`uniform_resource_id`);
CREATE UNIQUE INDEX IF NOT EXISTS `uniform_resource_edge_graph_name_nature_node_id_uniform_resource_id_unique` ON `uniform_resource_edge` (`graph_name`,`nature`,`node_id`,`uniform_resource_id`);
CREATE INDEX IF NOT EXISTS `idx_uniform_resource_transform__uniform_resource_id__content_digest` ON `uniform_resource_transform` (`uniform_resource_id`,`content_digest`);
CREATE UNIQUE INDEX IF NOT EXISTS `uniform_resource_transform_uniform_resource_id_content_digest_nature_size_bytes_unique` ON `uniform_resource_transform` (`uniform_resource_id`,`content_digest`,`nature`,`size_bytes`);
CREATE UNIQUE INDEX IF NOT EXISTS `unq_path_match_regex` ON `ur_ingest_resource_path_match_rule` (`namespace`,`regex`);
CREATE UNIQUE INDEX IF NOT EXISTS `ur_ingest_resource_path_rewrite_rule_namespace_regex_replace_unique` ON `ur_ingest_resource_path_rewrite_rule` (`namespace`,`regex`,`replace`);
CREATE UNIQUE INDEX IF NOT EXISTS `ur_ingest_session_device_id_created_at_unique` ON `ur_ingest_session` (`device_id`,`created_at`);
CREATE INDEX IF NOT EXISTS `idx_ur_ingest_session_attachment__uniform_resource_id__content` ON `ur_ingest_session_attachment` (`uniform_resource_id`,`content`);
CREATE UNIQUE INDEX IF NOT EXISTS `ur_ingest_session_attachment_uniform_resource_id_checksum_nature_size_unique` ON `ur_ingest_session_attachment` (`uniform_resource_id`,`checksum`,`nature`,`size`);
CREATE INDEX IF NOT EXISTS `idx_ur_ingest_session_fs_path__ingest_session_id__root_path` ON `ur_ingest_session_fs_path` (`ingest_session_id`,`root_path`);
CREATE UNIQUE INDEX IF NOT EXISTS `ur_ingest_session_fs_path_ingest_session_id_root_path_created_at_unique` ON `ur_ingest_session_fs_path` (`ingest_session_id`,`root_path`,`created_at`);
CREATE INDEX IF NOT EXISTS `idx_ur_ingest_session_fs_path_entry__ingest_session_id__file_path_abs` ON `ur_ingest_session_fs_path_entry` (`ingest_session_id`,`file_path_abs`);
CREATE UNIQUE INDEX IF NOT EXISTS `uq_ur_ingest_session_fs_path_entry__ingest_session_id__ingest_fs_path_id__file_path_abs` ON `ur_ingest_session_fs_path_entry` (`ingest_session_id`,`ingest_fs_path_id`,`file_path_abs`);
CREATE INDEX IF NOT EXISTS `idx_ur_ingest_session_imap_account__ingest_session_id__email` ON `ur_ingest_session_imap_account` (`ingest_session_id`,`email`);
CREATE UNIQUE INDEX IF NOT EXISTS `ur_ingest_session_imap_account_ingest_session_id_email_unique` ON `ur_ingest_session_imap_account` (`ingest_session_id`,`email`);
CREATE INDEX IF NOT EXISTS `idx_ur_ingest_session_imap_acct_folder__ingest_session_id__folder_name` ON `ur_ingest_session_imap_acct_folder` (`ingest_session_id`,`folder_name`);
CREATE UNIQUE INDEX IF NOT EXISTS `ur_ingest_session_imap_acct_folder_ingest_account_id_folder_name_unique` ON `ur_ingest_session_imap_acct_folder` (`ingest_account_id`,`folder_name`);
CREATE INDEX IF NOT EXISTS `idx_ur_ingest_session_imap_acct_folder_message__ingest_session_id` ON `ur_ingest_session_imap_acct_folder_message` (`ingest_session_id`);
CREATE UNIQUE INDEX IF NOT EXISTS `ur_ingest_session_imap_acct_folder_message_message_message_id_unique` ON `ur_ingest_session_imap_acct_folder_message` (`message`,`message_id`);
CREATE UNIQUE INDEX IF NOT EXISTS `ur_ingest_session_osquery_ms_log_node_key_log_type_log_data_unique` ON `ur_ingest_session_osquery_ms_log` (`node_key`,`log_type`,`log_data`);
CREATE INDEX IF NOT EXISTS `idx_ur_ingest_session_task__ingest_session_id` ON `ur_ingest_session_task` (`ingest_session_id`);
CREATE INDEX IF NOT EXISTS `idx_ur_ingest_session_udi_pgp_sql__ingest_session_id` ON `ur_ingest_session_udi_pgp_sql` (`ingest_session_id`);
CREATE UNIQUE INDEX IF NOT EXISTS `ur_ingest_session_udi_pgp_sql_sql_ingest_session_id_unique` ON `ur_ingest_session_udi_pgp_sql` (`sql`,`ingest_session_id`);
CREATE VIEW IF NOT EXISTS `code_notebook_cell_latest` AS select "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", "interpretable_code", "interpretable_code_hash", "description", "cell_governance", "arguments", "activity_log", COALESCE("updated_at", "created_at") as "version_timestamp" from "code_notebook_cell" where "code_notebook_cell"."code_notebook_cell_id" IN (
      SELECT code_notebook_cell_id 
      FROM (
        SELECT code_notebook_cell_id,
               ROW_NUMBER() OVER (
                 PARTITION BY code_notebook_cell_id
                 ORDER BY COALESCE(updated_at, created_at) DESC
               ) AS rn
        FROM code_notebook_cell
      ) ranked WHERE rn = 1
    );
CREATE VIEW IF NOT EXISTS `code_notebook_cell_versions` AS select "notebook_name", "notebook_kernel_id", "cell_name", COUNT(*) OVER(PARTITION BY "notebook_name", "cell_name") as "versions", "code_notebook_cell_id" from "code_notebook_cell" order by "code_notebook_cell"."notebook_name", "code_notebook_cell"."cell_name";
CREATE VIEW IF NOT EXISTS `code_notebook_migration_sql` AS 
  SELECT 'BEGIN TRANSACTION;

  ' ||
        'CREATE TEMP TABLE IF NOT EXISTS "session_state_ephemeral" (
      "key" TEXT PRIMARY KEY NOT NULL,
      "value" TEXT NOT NULL
    );

    ' ||
        GROUP_CONCAT(
          CASE
            -- Case 1: Non-idempotent and already executed
            WHEN c.is_idempotent = FALSE AND s.code_notebook_cell_id IS NOT NULL THEN
              '-- ' || c.notebook_name || '.' || c.cell_name || ' not included because it is non-idempotent and was already executed on ' || s.transitioned_at || '

  '
            -- Case 2: Idempotent and not yet executed, idempotent and being reapplied, or non-idempotent and being run for the first time
            ELSE
              '-- ' || c.notebook_name || '.' || c.cell_name || '
  ' ||
              CASE
                -- First execution (non-idempotent or idempotent)
                WHEN s.code_notebook_cell_id IS NULL THEN
                  '-- Executing for the first time.
  '
                -- Reapplying execution (idempotent)
                ELSE
                  '-- Reapplying execution. Last executed on ' || s.transitioned_at || '
  '
              END ||
              c.interpretable_code || '
  ' ||
              'INSERT INTO code_notebook_state (code_notebook_state_id, code_notebook_cell_id, from_state, to_state, transition_reason, created_at) ' ||
              'VALUES (' ||
              '''' || c.code_notebook_cell_id || '__' || strftime('%Y%m%d%H%M%S', 'now') || '''' || ', ' ||
              '''' || c.code_notebook_cell_id || '''' || ', ' ||
              '''MIGRATION_CANDIDATE''' || ', ' ||
              '''EXECUTED''' || ', ' ||
              CASE
                WHEN s.code_notebook_cell_id IS NULL THEN '''Migration'''
                ELSE '''Reapplication'''
              END || ', ' ||
              'CURRENT_TIMESTAMP' || ')' || '
  ' ||
              'ON CONFLICT(code_notebook_cell_id, from_state, to_state) DO UPDATE SET updated_at = CURRENT_TIMESTAMP, ' ||
                'transition_reason = ''Reapplied ' || datetime('now', 'localtime') || ''';' || '
  '
          END,
          '
  '
        ) || '

  COMMIT;' as migration_sql 
  FROM code_notebook_sql_cell_migratable c
  LEFT JOIN code_notebook_state s
    ON c.code_notebook_cell_id = s.code_notebook_cell_id AND s.to_state = 'EXECUTED'
  ORDER BY c.cell_name;
CREATE VIEW IF NOT EXISTS `code_notebook_sql_cell_migratable` AS select "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", "interpretable_code", "interpretable_code_hash", "description", "cell_governance", "arguments", "activity_log", CASE WHEN "cell_name" LIKE '%_once_%' THEN FALSE ELSE TRUE END as "is_idempotent" from "code_notebook_cell" where "code_notebook_cell"."notebook_name" = 'ConstructionSqlNotebook' order by "code_notebook_cell"."cell_name";
CREATE VIEW IF NOT EXISTS `code_notebook_sql_cell_migratable_not_executed` AS select "code_notebook_cell"."code_notebook_cell_id", "code_notebook_cell"."notebook_kernel_id", "code_notebook_cell"."notebook_name", "code_notebook_cell"."cell_name", "code_notebook_cell"."interpretable_code", "code_notebook_cell"."interpretable_code_hash", "code_notebook_cell"."description", "code_notebook_cell"."cell_governance", "code_notebook_cell"."arguments", "code_notebook_cell"."activity_log" from "code_notebook_cell" left join "code_notebook_state" on ("code_notebook_cell"."code_notebook_cell_id" = "code_notebook_state"."code_notebook_cell_id" and "code_notebook_state"."to_state" = 'EXECUTED') where ("code_notebook_cell"."notebook_name" = 'ConstructionSqlNotebook' and "code_notebook_state"."code_notebook_cell_id" IS NULL) order by "code_notebook_cell"."cell_name";
CREATE VIEW IF NOT EXISTS `code_notebook_sql_cell_migratable_state` AS select "code_notebook_cell"."code_notebook_cell_id", "code_notebook_cell"."notebook_kernel_id", "code_notebook_cell"."notebook_name", "code_notebook_cell"."cell_name", "code_notebook_cell"."interpretable_code", "code_notebook_cell"."interpretable_code_hash", "code_notebook_cell"."description", "code_notebook_cell"."cell_governance", "code_notebook_cell"."arguments", "code_notebook_cell"."activity_log", "code_notebook_state"."from_state", "code_notebook_state"."to_state", "code_notebook_state"."transition_reason", "code_notebook_state"."transition_result", "code_notebook_state"."transitioned_at" from "code_notebook_cell" inner join "code_notebook_state" on "code_notebook_cell"."code_notebook_cell_id" = "code_notebook_state"."code_notebook_cell_id" where "code_notebook_cell"."notebook_name" = 'ConstructionSqlNotebook' order by "code_notebook_cell"."cell_name";
CREATE VIEW IF NOT EXISTS `code_notebook_sql_cell_migratable_version` AS select "code_notebook_cell_id", "notebook_name", "cell_name", "interpretable_code", "interpretable_code_hash", CASE WHEN "cell_name" LIKE '%_once_%' THEN FALSE ELSE TRUE END as "is_idempotent", COALESCE("updated_at", "created_at") as "version_timestamp" from "code_notebook_cell" where "code_notebook_cell"."notebook_name" = 'ConstructionSqlNotebook' order by "code_notebook_cell"."cell_name";
CREATE VIEW IF NOT EXISTS `console_content_tabular` AS select 'table' as "tabular_nature", table_name as "tabular_name", info_schema_web_ui_path as "info_schema_web_ui_path", info_schema_link_abbrev_md as "info_schema_link_abbrev_md", info_schema_link_full_md as "info_schema_link_full_md", content_web_ui_path as "content_web_ui_path", content_web_ui_link_abbrev_md as "content_web_ui_link_abbrev_md", content_web_ui_link_full_md as "content_web_ui_link_full_md" from "console_information_schema_table" union all select 'view' as "tabular_nature", view_name as "tabular_name", info_schema_web_ui_path as "info_schema_web_ui_path", info_schema_link_abbrev_md as "info_schema_link_abbrev_md", info_schema_link_full_md as "info_schema_link_full_md", content_web_ui_path as "content_web_ui_path", content_web_ui_link_abbrev_md as "content_web_ui_link_abbrev_md", content_web_ui_link_full_md as "content_web_ui_link_full_md" from "console_information_schema_view";
CREATE VIEW IF NOT EXISTS `console_information_schema_table` AS 
  SELECT
    tbl.name AS table_name,
    col.name AS column_name,
    col.type AS data_type,
    CASE WHEN col.pk = 1 THEN 'Yes' ELSE 'No' END AS is_primary_key,
    CASE WHEN col."notnull" = 1 THEN 'Yes' ELSE 'No' END AS is_not_null,
    col.dflt_value AS default_value,
    'console/info-schema/table.sql?name=' || tbl.name || '&stats=yes' as info_schema_web_ui_path,
    '[Content](console/info-schema/table.sql?name=' || tbl.name || '&stats=yes)' as info_schema_link_abbrev_md,
    '[' || tbl.name || ' (table) Schema](console/info-schema/table.sql?name=' || tbl.name || '&stats=yes)' as info_schema_link_full_md,
    'console/content/table/' || tbl.name || '.sql?stats=yes' as content_web_ui_path,
    '[Content]($SITE_PREFIX_URL/console/content/table/' || tbl.name || '.sql?stats=yes)' as content_web_ui_link_abbrev_md,
    '[' || tbl.name || ' (table) Content](console/content/table/' || tbl.name || '.sql?stats=yes)' as content_web_ui_link_full_md,
    tbl.sql as sql_ddl
  FROM sqlite_master tbl
  JOIN pragma_table_info(tbl.name) col
  WHERE tbl.type = 'table' AND tbl.name NOT LIKE 'sqlite_%'
;
CREATE VIEW IF NOT EXISTS `console_information_schema_table_col_fkey` AS 
  SELECT
    tbl.name AS table_name,
    f."from" AS column_name,
    f."from" || ' references ' || f."table" || '.' || f."to" AS foreign_key
  FROM sqlite_master tbl
  JOIN pragma_foreign_key_list(tbl.name) f
  WHERE tbl.type = 'table' AND tbl.name NOT LIKE 'sqlite_%'
;
CREATE VIEW IF NOT EXISTS `console_information_schema_table_col_index` AS 
  SELECT
    tbl.name AS table_name,
    pi.name AS column_name,
    idx.name AS index_name
  FROM sqlite_master tbl
  JOIN pragma_index_list(tbl.name) idx
  JOIN pragma_index_info(idx.name) pi
  WHERE tbl.type = 'table' AND tbl.name NOT LIKE 'sqlite_%'
;
CREATE VIEW IF NOT EXISTS `console_information_schema_view` AS 
  SELECT
    vw.name AS view_name,
    col.name AS column_name,
    col.type AS data_type,
    '/console/info-schema/view.sql?name=' || vw.name || '&stats=yes' as info_schema_web_ui_path,
    '[Content](console/info-schema/view.sql?name=' || vw.name || '&stats=yes)' as info_schema_link_abbrev_md,
    '[' || vw.name || ' (view) Schema](console/info-schema/view.sql?name=' || vw.name || '&stats=yes)' as info_schema_link_full_md,
    '/console/content/view/' || vw.name || '.sql?stats=yes' as content_web_ui_path,
    '[Content]($SITE_PREFIX_URL/console/content/view/' || vw.name || '.sql?stats=yes)' as content_web_ui_link_abbrev_md,
    '[' || vw.name || ' (view) Content](console/content/view/' || vw.name || '.sql?stats=yes)' as content_web_ui_link_full_md,
    vw.sql as sql_ddl
  FROM sqlite_master vw
  JOIN pragma_table_info(vw.name) col
  WHERE vw.type = 'view' AND vw.name NOT LIKE 'sqlite_%'
;
CREATE VIEW IF NOT EXISTS `device_graph_analytics` AS 
SELECT
    'summary' as metric_type,
    'total_snmp_devices' as metric_name,
    COUNT(*) as metric_value,
    NULL as additional_info
FROM surveilr_snmp_device
WHERE status = 'active'

UNION ALL

SELECT
    'summary' as metric_type,
    'total_osquery_nodes' as metric_name,
    COUNT(*) as metric_value,
    NULL as additional_info
FROM surveilr_osquery_ms_node
WHERE status = 'active'

UNION ALL

SELECT
    'summary' as metric_type,
    'total_correlations' as metric_name,
    COUNT(*) as metric_value,
    NULL as additional_info
FROM device_graph_correlations

UNION ALL

SELECT
    'summary' as metric_type,
    'correlation_types' as metric_name,
    COUNT(DISTINCT correlation_type) as metric_value,
    GROUP_CONCAT(DISTINCT correlation_type) as additional_info
FROM device_graph_correlations

UNION ALL

SELECT
    'correlation_by_type' as metric_type,
    correlation_type as metric_name,
    COUNT(*) as metric_value,
    printf('avg_confidence: %.2f', AVG(confidence_score)) as additional_info
FROM device_graph_correlations
GROUP BY correlation_type

UNION ALL

SELECT
    'collection_stats' as metric_type,
    'total_snmp_collections' as metric_name,
    COUNT(*) as metric_value,
    printf('unique_devices: %d', COUNT(DISTINCT device_key)) as additional_info
FROM surveilr_snmp_collection

UNION ALL

SELECT
    'collection_stats' as metric_type,
    'collection_activity_last_24h' as metric_name,
    COUNT(*) as metric_value,
    printf('devices_active: %d', COUNT(DISTINCT device_key)) as additional_info
FROM surveilr_snmp_collection
WHERE collected_at > datetime('now', '-24 hours');
CREATE VIEW IF NOT EXISTS `device_graph_correlations` AS 
SELECT DISTINCT
    ure1.node_id as snmp_device_key,
    ure1.uniform_resource_id as osquery_node_key,
    CASE
        WHEN ure1.nature LIKE '%ip_address_match%' THEN 'IP Address Match'
        WHEN ure1.nature LIKE '%hostname_match%' THEN 'Hostname Match'
        WHEN ure1.nature LIKE '%mac_address_match%' THEN 'MAC Address Match'
        WHEN ure1.nature LIKE '%network_topology%' THEN 'Network Topology'
        WHEN ure1.nature LIKE '%manual%' THEN 'Manual'
        ELSE 'Unknown'
    END as correlation_type,
    CASE
        WHEN ure1.nature LIKE '%ip_address_match%' THEN 0.95
        WHEN ure1.nature LIKE '%hostname_match%' THEN 0.85
        WHEN ure1.nature LIKE '%mac_address_match%' THEN 0.90
        WHEN ure1.nature LIKE '%network_topology%' THEN 0.70
        WHEN ure1.nature LIKE '%manual%' THEN 1.0
        ELSE 0.5
    END as confidence_score,
    json_extract(ure1.elaboration, '$.snmp_host') as snmp_host,
    json_extract(ure1.elaboration, '$.correlation_method') as correlation_method,
    ure1.elaboration as evidence
FROM uniform_resource_edge ure1
WHERE ure1.graph_name = 'device_graph'
AND ure1.nature LIKE 'snmp_to_osquery_%'
ORDER BY ure1.node_id, ure1.uniform_resource_id;
CREATE VIEW IF NOT EXISTS `device_graph_overview` AS 
SELECT
    'snmp_device' as device_type,
    sd.device_key as device_id,
    sd.snmp_host as primary_identifier,
    sd.device_type as device_category,
    sd.device_description as description,
    sd.status,
    sd.created_at,
    sd.updated_at,
    json_object(
        'snmp_port', sd.snmp_port,
        'snmp_community', sd.snmp_community,
        'snmp_version', sd.snmp_version,
        'snmp_timeout', sd.snmp_timeout,
        'snmp_retries', sd.snmp_retries
    ) as device_metadata
FROM surveilr_snmp_device sd
WHERE sd.status = 'active'

UNION ALL

SELECT
    'osquery_node' as device_type,
    osq.node_key as device_id,
    osq.host_identifier as primary_identifier,
    'endpoint' as device_category,
    osq.os_version as description,
    osq.status,
    osq.created_at,
    osq.updated_at,
    json_object(
        'last_seen', osq.last_seen,
        'platform', osq.platform,
        'osquery_version', osq.osquery_version,
        'device_id', osq.device_id
    ) as device_metadata
FROM surveilr_osquery_ms_node osq
WHERE osq.status = 'active';
CREATE VIEW IF NOT EXISTS `email_messages_with_timezone` AS 
SELECT
    m.*,
    -- Smart timezone conversion based on original timezone
    CASE
        -- If already IST (+0530), just extract the time
        WHEN date LIKE '%+0530%' THEN substr(date, 18, 8)
        -- If UTC (+0000), convert to IST
        WHEN date LIKE '%+0000%' THEN time(substr(date, 18, 8), '+5 hours', '+30 minutes')
        -- If EST (-0500), convert to IST
        WHEN date LIKE '%-0500%' THEN time(substr(date, 18, 8), '+10 hours', '+30 minutes')
        -- If PST (-0800), convert to IST
        WHEN date LIKE '%-0800%' THEN time(substr(date, 18, 8), '+13 hours', '+30 minutes')
        -- Default: assume UTC and convert
        ELSE time(substr(date, 18, 8), '+5 hours', '+30 minutes')
    END as ist_time,

    -- Always show UTC time (convert from any timezone to UTC first)
    CASE
        WHEN date LIKE '%+0530%' THEN time(substr(date, 18, 8), '-5 hours', '-30 minutes')
        WHEN date LIKE '%+0000%' THEN substr(date, 18, 8)
        WHEN date LIKE '%-0500%' THEN time(substr(date, 18, 8), '+5 hours')
        WHEN date LIKE '%-0800%' THEN time(substr(date, 18, 8), '+8 hours')
        ELSE substr(date, 18, 8)
    END as utc_time,

    -- Detect original timezone more accurately
    CASE
        WHEN date LIKE '%+0530%' THEN 'IST'
        WHEN date LIKE '%+0000%' THEN 'UTC'
        WHEN date LIKE '%-0500%' THEN 'EST'
        WHEN date LIKE '%-0800%' THEN 'PST'
        ELSE 'Unknown'
    END as detected_timezone
FROM ur_ingest_session_imap_acct_folder_message m;
CREATE VIEW IF NOT EXISTS `filesystem_graph` AS select "uniform_resource_edge"."graph_name", "uniform_resource"."uniform_resource_id", "uniform_resource"."nature", "uniform_resource"."uri", "ur_ingest_session_fs_path"."ur_ingest_session_fs_path_id", "ur_ingest_session_fs_path"."root_path" from "uniform_resource_edge" inner join "uniform_resource" on "uniform_resource_edge"."uniform_resource_id" = "uniform_resource"."uniform_resource_id" inner join "ur_ingest_session_fs_path" on "uniform_resource_edge"."node_id" = "ur_ingest_session_fs_path"."ur_ingest_session_fs_path_id" where "uniform_resource_edge"."graph_name" = 'filesystem';
CREATE VIEW IF NOT EXISTS `imap_graph` AS select "uniform_resource_edge"."graph_name", "uniform_resource"."uniform_resource_id", "uniform_resource"."nature", "uniform_resource"."uri", "uniform_resource"."content", "ur_ingest_session_imap_acct_folder_message"."ur_ingest_session_imap_acct_folder_message_id", "ur_ingest_session_imap_acct_folder_message"."ingest_imap_acct_folder_id", "ur_ingest_session_imap_acct_folder_message"."message_id" from "uniform_resource_edge" inner join "uniform_resource" on "uniform_resource_edge"."uniform_resource_id" = "uniform_resource"."uniform_resource_id" inner join "ur_ingest_session_imap_acct_folder_message" on "uniform_resource_edge"."node_id" = "ur_ingest_session_imap_acct_folder_message"."ur_ingest_session_imap_acct_folder_message_id" where "uniform_resource_edge"."graph_name" = 'imap';
CREATE VIEW IF NOT EXISTS `network_device_topology` AS 
SELECT
    sd.device_key,
    sd.snmp_host,
    sd.device_type,
    -- Extract network information from SNMP collections
    COALESCE(
        (SELECT sc.oid_value
         FROM surveilr_snmp_collection sc
         WHERE sc.device_key = sd.device_key
         AND sc.oid LIKE '%.1.3.6.1.2.1.1.1.%'
         LIMIT 1),
        'Unknown'
    ) as system_description,
    COALESCE(
        (SELECT sc.oid_value
         FROM surveilr_snmp_collection sc
         WHERE sc.device_key = sd.device_key
         AND sc.oid LIKE '%.1.3.6.1.2.1.1.5.%'
         LIMIT 1),
        'Unknown'
    ) as system_name,
    -- Count correlated devices
    (SELECT COUNT(*)
     FROM device_graph_correlations dgc
     WHERE dgc.snmp_device_key = sd.device_key
    ) as correlated_devices_count,
    sd.status,
    sd.created_at
FROM surveilr_snmp_device sd
WHERE sd.status = 'active'
ORDER BY sd.snmp_host;
CREATE VIEW IF NOT EXISTS `orchestration_execution_success_rate_by_type` AS select "exec_nature", count(*) as "total_executions", sum(CASE WHEN "orchestration_session_exec"."exec_status" = 0 THEN 1 ELSE 0 END) as "successful_executions", (CAST(SUM(CASE WHEN "exec_status" = 0 THEN 1 ELSE 0 END) AS FLOAT) / COUNT(*)) * 100 as "success_rate" from "orchestration_session_exec" group by "orchestration_session_exec"."exec_nature";
CREATE VIEW IF NOT EXISTS `orchestration_executions_by_type` AS select "exec_nature", count("orchestration_session_exec_id") as "execution_count" from "orchestration_session_exec" group by "orchestration_session_exec"."exec_nature";
CREATE VIEW IF NOT EXISTS `orchestration_issue_remediation` AS select "orchestration_session_issue_id", "issue_type", "issue_message", "remediation" from "orchestration_session_issue" where "orchestration_session_issue"."remediation" IS NOT NULL;
CREATE VIEW IF NOT EXISTS `orchestration_logs_by_session` AS select "orchestration_session"."orchestration_session_id", "orchestration_nature"."nature", "orchestration_session_log"."category", count("orchestration_session_log"."orchestration_session_log_id") as "log_count" from "orchestration_session" inner join "orchestration_nature" on "orchestration_session"."orchestration_nature_id" = "orchestration_nature"."orchestration_nature_id" inner join "orchestration_session_exec" on "orchestration_session"."orchestration_session_id" = "orchestration_session_exec"."session_id" inner join "orchestration_session_log" on "orchestration_session_exec"."orchestration_session_exec_id" = "orchestration_session_log"."parent_exec_id" group by "orchestration_session"."orchestration_session_id", "orchestration_nature"."nature", "orchestration_session_log"."category";
CREATE VIEW IF NOT EXISTS `orchestration_session_by_device` AS select "device"."device_id", "device"."name", count("orchestration_session"."orchestration_session_id") as "session_count" from "orchestration_session" inner join "device" on "orchestration_session"."device_id" = "device"."device_id" group by "device"."device_id", "device"."name";
CREATE VIEW IF NOT EXISTS `orchestration_session_duration` AS select "orchestration_session"."orchestration_session_id", "orchestration_nature"."nature", "orchestration_session"."orch_started_at", "orchestration_session"."orch_finished_at", (JULIANDAY("orchestration_session"."orch_finished_at") - JULIANDAY("orchestration_session"."orch_started_at")) * 24 * 60 * 60 as "duration_seconds" from "orchestration_session" inner join "orchestration_nature" on "orchestration_session"."orchestration_nature_id" = "orchestration_nature"."orchestration_nature_id" where "orchestration_session"."orch_finished_at" IS NOT NULL;
CREATE VIEW IF NOT EXISTS `orchestration_session_script` AS select "orchestration_session"."orchestration_session_id", "orchestration_nature"."nature", count("orchestration_session_entry"."orchestration_session_entry_id") as "script_count" from "orchestration_session" inner join "orchestration_nature" on "orchestration_session"."orchestration_nature_id" = "orchestration_nature"."orchestration_nature_id" inner join "orchestration_session_entry" on "orchestration_session"."orchestration_session_id" = "orchestration_session_entry"."session_id" group by "orchestration_session"."orchestration_session_id", "orchestration_nature"."nature";
CREATE VIEW IF NOT EXISTS `orchestration_session_summary` AS select "issue_type", count("orchestration_session_issue_id") as "issue_count" from "orchestration_session_issue" group by "orchestration_session_issue"."issue_type";
CREATE VIEW IF NOT EXISTS `orchestration_success_rate` AS select "orchestration_nature"."nature", count(*) as "total_sessions", sum(CASE WHEN "orchestration_session_state"."to_state" = 'surveilr_orch_completed' THEN 1 ELSE 0 END) as "successful_sessions", (CAST(SUM(CASE WHEN "orchestration_session_state"."to_state" = 'surveilr_orch_completed' THEN 1 ELSE 0 END) AS FLOAT) / COUNT(*)) * 100 as "success_rate" from "orchestration_session" inner join "orchestration_nature" on "orchestration_session"."orchestration_nature_id" = "orchestration_nature"."orchestration_nature_id" inner join "orchestration_session_state" on "orchestration_session"."orchestration_session_id" = "orchestration_session_state"."session_id" where "orchestration_session_state"."to_state" IN ('surveilr_orch_completed', 'surveilr_orch_failed') group by "orchestration_nature"."nature";
CREATE VIEW IF NOT EXISTS `rssd_statistics_overview` AS select (SELECT ROUND(page_count * page_size / (1024.0 * 1024), 2) FROM pragma_page_count(), pragma_page_size()) as "db_size_mb", (SELECT ROUND(page_count * page_size / (1024.0 * 1024 * 1024), 4) FROM pragma_page_count(), pragma_page_size()) as "db_size_gb", (SELECT COUNT(*) FROM sqlite_master WHERE type = 'table') as "total_tables", (SELECT COUNT(*) FROM sqlite_master WHERE type = 'index') as "total_indexes", (SELECT SUM(tbl_rows) FROM (SELECT name, (SELECT COUNT(*) FROM sqlite_master sm WHERE sm.type='table' AND sm.name=t.name) AS tbl_rows FROM sqlite_master t WHERE type='table')) as "total_rows", (SELECT page_size FROM pragma_page_size()) as "page_size", (SELECT page_count FROM pragma_page_count()) as "total_pages" from (SELECT 1) AS dummy;
CREATE VIEW IF NOT EXISTS `rssd_table_statistic` AS 
  SELECT 
    m.name AS table_name,
    (SELECT COUNT(*) FROM pragma_table_info(m.name)) AS total_columns,
    (SELECT COUNT(*) FROM pragma_index_list(m.name)) AS total_indexes,
    (SELECT COUNT(*) FROM pragma_foreign_key_list(m.name)) AS foreign_keys,
    (SELECT COUNT(*) FROM pragma_table_info(m.name) WHERE pk != 0) AS primary_keys,
    (SELECT table_size_mb FROM surveilr_table_size WHERE table_name = m.name) AS table_size_mb
  FROM sqlite_master m
  WHERE m.type = 'table'
;
CREATE VIEW IF NOT EXISTS `snmp_collection_summary` AS 
SELECT
    sc.device_key,
    sd.snmp_host,
    sc.oid_type,
    COUNT(*) as collection_count,
    COUNT(DISTINCT sc.oid) as unique_oids,
    MIN(sc.collected_at) as first_collection,
    MAX(sc.collected_at) as latest_collection,
    COUNT(DISTINCT DATE(sc.collected_at)) as collection_days
FROM surveilr_snmp_collection sc
JOIN surveilr_snmp_device sd ON sc.device_key = sd.device_key
GROUP BY sc.device_key, sd.snmp_host, sc.oid_type
ORDER BY sd.snmp_host, sc.oid_type;
CREATE VIEW IF NOT EXISTS `snmp_device_inventory` AS 
SELECT
    sd.device_key,
    sd.snmp_host,
    sd.snmp_port,
    sd.device_type,
    sd.device_description,
    sd.status,
    sd.created_at,
    COUNT(sc.surveilr_snmp_collection_id) as total_collections,
    MAX(sc.collected_at) as last_collection_time,
    COUNT(DISTINCT sc.oid) as unique_oids_collected,
    AVG(
        CASE
            WHEN sc.collected_at > datetime('now', '-1 hour') THEN 1
            ELSE 0
        END
    ) as recent_activity_score
FROM surveilr_snmp_device sd
LEFT JOIN surveilr_snmp_collection sc ON sd.device_key = sc.device_key
GROUP BY sd.device_key, sd.snmp_host, sd.snmp_port, sd.device_type,
         sd.device_description, sd.status, sd.created_at
ORDER BY sd.status, sd.snmp_host;
CREATE VIEW IF NOT EXISTS `snmp_oid_performance` AS 
SELECT
    sc.oid,
    sc.oid_type,
    COUNT(*) as total_collections,
    COUNT(DISTINCT sc.device_key) as devices_collecting,
    COUNT(DISTINCT DATE(sc.collected_at)) as collection_days,
    MIN(sc.collected_at) as first_seen,
    MAX(sc.collected_at) as last_seen,
    -- Calculate collection frequency (avoid nested aggregates)
    CAST(
        COUNT(*) * 1.0 /
        NULLIF(MAX(julianday(sc.collected_at)) - MIN(julianday(sc.collected_at)), 0)
    AS REAL) as avg_collections_per_day,
    -- Sample values for diversity analysis
    COUNT(DISTINCT sc.oid_value) as unique_values_count,
    GROUP_CONCAT(DISTINCT sc.oid_value) as sample_values
FROM surveilr_snmp_collection sc
GROUP BY sc.oid, sc.oid_type
HAVING COUNT(*) > 0
ORDER BY total_collections DESC, devices_collecting DESC;
CREATE VIEW IF NOT EXISTS `uniform_resource_file` AS select "uniform_resource"."uniform_resource_id", "uniform_resource"."nature", "ur_ingest_session_fs_path"."root_path", "ur_ingest_session_fs_path_entry"."file_path_rel", "uniform_resource"."size_bytes" from "uniform_resource" left join "uniform_resource_edge" on ("uniform_resource"."uniform_resource_id" = "uniform_resource_edge"."uniform_resource_id" and "uniform_resource_edge"."nature" = 'ingest_fs_path') left join "ur_ingest_session_fs_path" on "uniform_resource_edge"."node_id" = "ur_ingest_session_fs_path"."ur_ingest_session_fs_path_id" left join "ur_ingest_session_fs_path_entry" on "uniform_resource"."uniform_resource_id" = "ur_ingest_session_fs_path_entry"."uniform_resource_id";
CREATE VIEW IF NOT EXISTS `uniform_resource_imap` AS select "uniform_resource"."uniform_resource_id", "uniform_resource_graph"."name", "ur_ingest_session_imap_account"."ur_ingest_session_imap_account_id", "ur_ingest_session_imap_account"."email", "ur_ingest_session_imap_account"."host", "ur_ingest_session_imap_acct_folder_message"."subject", "ur_ingest_session_imap_acct_folder_message"."from", "ur_ingest_session_imap_acct_folder_message"."message", "ur_ingest_session_imap_acct_folder_message"."date", "ur_ingest_session_imap_acct_folder"."ur_ingest_session_imap_acct_folder_id", "ur_ingest_session_imap_acct_folder"."ingest_account_id", "ur_ingest_session_imap_acct_folder"."folder_name", "uniform_resource"."size_bytes", "uniform_resource"."nature", "uniform_resource"."content" from "uniform_resource" inner join "uniform_resource_edge" on "uniform_resource_edge"."uniform_resource_id" = "uniform_resource"."uniform_resource_id" inner join "uniform_resource_graph" on "uniform_resource_graph"."name" = "uniform_resource_edge"."graph_name" inner join "ur_ingest_session_imap_acct_folder_message" on "ur_ingest_session_imap_acct_folder_message"."ur_ingest_session_imap_acct_folder_message_id" = "uniform_resource_edge"."node_id" inner join "ur_ingest_session_imap_acct_folder" on "ur_ingest_session_imap_acct_folder_message"."ingest_imap_acct_folder_id" = "ur_ingest_session_imap_acct_folder"."ur_ingest_session_imap_acct_folder_id" left join "ur_ingest_session_imap_account" on "ur_ingest_session_imap_account"."ur_ingest_session_imap_account_id" = "ur_ingest_session_imap_acct_folder"."ingest_account_id" where ("uniform_resource"."nature" = 'text' and "uniform_resource_graph"."name" = 'imap' and "uniform_resource"."ingest_session_imap_acct_folder_message" IS NOT NULL);
CREATE VIEW IF NOT EXISTS `uniform_resource_imap_content` AS select "uniform_resource_imap"."uniform_resource_id", base_ur.uniform_resource_id as "base_id", ext_ur.uniform_resource_id as "ext_id", base_ur.uri as "base_uri", ext_ur.uri as "ext_uri", base_ur.nature as "base_nature", ext_ur.nature as "ext_nature", json_extract(part.value, '$.body.Html') as "html_content" from "uniform_resource_imap" inner join uniform_resource base_ur on base_ur.uniform_resource_id = "uniform_resource_imap"."uniform_resource_id" inner join uniform_resource ext_ur on ext_ur.uri = base_ur.uri || '/json' AND ext_ur.nature = 'json' cross join json_each(ext_ur.content, '$.parts') AS part where (ext_ur.nature = 'json' and json_extract(part.value, '$.body.Html') IS NOT NULL);
CREATE VIEW IF NOT EXISTS `ur_ingest_session_file_issue` AS select "ur_ingest_session"."device_id", "ur_ingest_session"."ur_ingest_session_id", "ur_ingest_session_fs_path"."ur_ingest_session_fs_path_id", "ur_ingest_session_fs_path"."root_path", "ur_ingest_session_fs_path_entry"."ur_ingest_session_fs_path_entry_id", "ur_ingest_session_fs_path_entry"."file_path_abs", "ur_ingest_session_fs_path_entry"."ur_status", "ur_ingest_session_fs_path_entry"."ur_diagnostics" from "ur_ingest_session_fs_path_entry" inner join "ur_ingest_session_fs_path" on "ur_ingest_session_fs_path_entry"."ingest_fs_path_id" = "ur_ingest_session_fs_path"."ur_ingest_session_fs_path_id" inner join "ur_ingest_session" on "ur_ingest_session_fs_path"."ingest_session_id" = "ur_ingest_session"."ur_ingest_session_id" where "ur_ingest_session_fs_path_entry"."ur_status" IS NOT NULL group by "ur_ingest_session"."device_id", "ur_ingest_session"."ur_ingest_session_id", "ur_ingest_session_fs_path"."ur_ingest_session_fs_path_id", "ur_ingest_session_fs_path"."root_path", "ur_ingest_session_fs_path_entry"."ur_ingest_session_fs_path_entry_id", "ur_ingest_session_fs_path_entry"."file_path_abs", "ur_ingest_session_fs_path_entry"."ur_status", "ur_ingest_session_fs_path_entry"."ur_diagnostics";
CREATE VIEW IF NOT EXISTS `ur_ingest_session_files_stats` AS select "device"."device_id", "ur_ingest_session"."ur_ingest_session_id", "ur_ingest_session"."ingest_started_at", "ur_ingest_session"."ingest_finished_at", COALESCE("ur_ingest_session_fs_path_entry"."file_extn", '') as "file_extension", "ur_ingest_session_fs_path"."ur_ingest_session_fs_path_id", "ur_ingest_session_fs_path"."root_path", count("ur_ingest_session_fs_path_entry"."uniform_resource_id") as "total_file_count", sum(CASE WHEN "uniform_resource"."content" IS NOT NULL THEN 1 ELSE 0 END) as "file_count_with_content", sum(CASE WHEN "uniform_resource"."frontmatter" IS NOT NULL THEN 1 ELSE 0 END) as "file_count_with_frontmatter", min("uniform_resource"."size_bytes") as "min_file_size_bytes", CAST(ROUND(AVG("uniform_resource"."size_bytes")) AS INTEGER) as "average_file_size_bytes", max("uniform_resource"."size_bytes") as "max_file_size_bytes", min("uniform_resource"."last_modified_at") as "oldest_file_last_modified_datetime", max("uniform_resource"."last_modified_at") as "youngest_file_last_modified_datetime" from "ur_ingest_session" inner join "device" on "ur_ingest_session"."device_id" = "device"."device_id" left join "ur_ingest_session_fs_path" on "ur_ingest_session"."ur_ingest_session_id" = "ur_ingest_session_fs_path"."ingest_session_id" left join "ur_ingest_session_fs_path_entry" on "ur_ingest_session_fs_path"."ur_ingest_session_fs_path_id" = "ur_ingest_session_fs_path_entry"."ingest_fs_path_id" left join "uniform_resource" on "ur_ingest_session_fs_path_entry"."uniform_resource_id" = "uniform_resource"."uniform_resource_id" group by "device"."device_id", "ur_ingest_session"."ur_ingest_session_id", "ur_ingest_session"."ingest_started_at", "ur_ingest_session"."ingest_finished_at", "ur_ingest_session_fs_path_entry"."file_extn", "ur_ingest_session_fs_path"."root_path" order by "device"."device_id", "ur_ingest_session"."ingest_finished_at", "ur_ingest_session_fs_path_entry"."file_extn";
CREATE VIEW IF NOT EXISTS `ur_ingest_session_files_stats_latest` AS select "device_id", "ur_ingest_session_id", "ingest_started_at", "ingest_finished_at", "file_extension", "ur_ingest_session_fs_path_id", "root_path", "total_file_count", "file_count_with_content", "file_count_with_frontmatter", "min_file_size_bytes", "average_file_size_bytes", "max_file_size_bytes", "oldest_file_last_modified_datetime", "youngest_file_last_modified_datetime" from "ur_ingest_session_files_stats" where "ur_ingest_session_files_stats"."ur_ingest_session_id" IN (
      SELECT "ur_ingest_session"."ur_ingest_session_id"
      FROM "ur_ingest_session"
      ORDER BY "ur_ingest_session"."ingest_finished_at" DESC
      LIMIT 1
    );
CREATE VIEW IF NOT EXISTS `ur_ingest_session_tasks_stats` AS select "device"."device_id", "ur_ingest_session"."ur_ingest_session_id", "ur_ingest_session"."ingest_started_at", "ur_ingest_session"."ingest_finished_at", COALESCE("ur_ingest_session_task"."ur_status", 'Ok') as "ur_status", COALESCE("uniform_resource"."nature", 'UNKNOWN') as "nature", count("ur_ingest_session_task"."uniform_resource_id") as "total_file_count", sum(CASE WHEN "uniform_resource"."content" IS NOT NULL THEN 1 ELSE 0 END) as "file_count_with_content", sum(CASE WHEN "uniform_resource"."frontmatter" IS NOT NULL THEN 1 ELSE 0 END) as "file_count_with_frontmatter", min("uniform_resource"."size_bytes") as "min_file_size_bytes", CAST(ROUND(AVG("uniform_resource"."size_bytes")) AS INTEGER) as "average_file_size_bytes", max("uniform_resource"."size_bytes") as "max_file_size_bytes", min("uniform_resource"."last_modified_at") as "oldest_file_last_modified_datetime", max("uniform_resource"."last_modified_at") as "youngest_file_last_modified_datetime" from "ur_ingest_session" inner join "device" on "ur_ingest_session"."device_id" = "device"."device_id" left join "ur_ingest_session_task" on "ur_ingest_session"."ur_ingest_session_id" = "ur_ingest_session_task"."ingest_session_id" left join "uniform_resource" on "ur_ingest_session_task"."uniform_resource_id" = "uniform_resource"."uniform_resource_id" group by "device"."device_id", "ur_ingest_session"."ur_ingest_session_id", "ur_ingest_session"."ingest_started_at", "ur_ingest_session"."ingest_finished_at", "ur_ingest_session_task"."captured_executable" order by "device"."device_id", "ur_ingest_session"."ingest_finished_at", "ur_ingest_session_task"."ur_status";
CREATE VIEW IF NOT EXISTS `ur_ingest_session_tasks_stats_latest` AS select "device_id", "ur_ingest_session_id", "ingest_started_at", "ingest_finished_at", "ur_status", "nature", "total_file_count", "file_count_with_content", "file_count_with_frontmatter", "min_file_size_bytes", "average_file_size_bytes", "max_file_size_bytes", "oldest_file_last_modified_datetime", "youngest_file_last_modified_datetime" from "ur_ingest_session_tasks_stats" where "ur_ingest_session_tasks_stats"."ur_ingest_session_id" IN (
      SELECT "ur_ingest_session"."ur_ingest_session_id"
      FROM "ur_ingest_session"
      ORDER BY "ur_ingest_session"."ingest_finished_at" DESC
      LIMIT 1
    );

-- Views generated from ../../universal/views.ts using Drizzle query builder
-- Views from ../../universal/views.ts will be created by Drizzle migrations
-- This ensures proper type safety and schema consistency
-- Views include: uniform_resource_file, orchestration_session_by_device, console_information_schema_table, etc.
-- Views are automatically generated when the schema is applied

-- ALL migration content (sessions, seeds, web UI, etc.) from bootstrapDDL()
-- Drizzle ORM-based bootstrap DDL

-- Session state and schema creation

CREATE TABLE IF NOT EXISTS "session_state_ephemeral" (
    "key" TEXT PRIMARY KEY NOT NULL,
    "value" TEXT NOT NULL
);
-- code provenance: `RssdInitSqlNotebook.bootstrapDDL` (file:///Users/mac/Downloads/www.surveilr.com/lib/std/lifecycle.sql.ts)
INSERT INTO "session_state_ephemeral" ("key", "value") VALUES ('current_user', 'SYSTEM') ON CONFLICT DO UPDATE SET value = excluded.value;
INSERT INTO "session_state_ephemeral" ("key", "value") VALUES ('current_user_name', 'UNKNOWN') ON CONFLICT DO UPDATE SET value = excluded.value;



-- Code notebook kernels MUST be inserted BEFORE any cells reference them

INSERT INTO "code_notebook_kernel" (
        "code_notebook_kernel_id", "kernel_name", "description", "mime_type", "file_extn", 
        "elaboration", "governance", "created_at", "created_by", "updated_at", "updated_by", 
        "deleted_at", "deleted_by", "activity_log"
      ) VALUES (
        'Documentation', 'Documentation', NULL, 'text/plain', '.txt',
        NULL, NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'), 
        NULL, NULL, NULL, NULL, NULL
      ) ON CONFLICT DO UPDATE SET  
        kernel_name = COALESCE(EXCLUDED.kernel_name, kernel_name), 
        description = COALESCE(EXCLUDED.description, description), 
        mime_type = COALESCE(EXCLUDED.mime_type, mime_type), 
        file_extn = COALESCE(EXCLUDED.file_extn, file_extn), 
        "updated_at" = CURRENT_TIMESTAMP, 
        "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_kernel" (
        "code_notebook_kernel_id", "kernel_name", "description", "mime_type", "file_extn", 
        "elaboration", "governance", "created_at", "created_by", "updated_at", "updated_by", 
        "deleted_at", "deleted_by", "activity_log"
      ) VALUES (
        'SQL', 'SQLite SQL Statements', NULL, 'application/sql', '.sql',
        NULL, NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'), 
        NULL, NULL, NULL, NULL, NULL
      ) ON CONFLICT DO UPDATE SET  
        kernel_name = COALESCE(EXCLUDED.kernel_name, kernel_name), 
        description = COALESCE(EXCLUDED.description, description), 
        mime_type = COALESCE(EXCLUDED.mime_type, mime_type), 
        file_extn = COALESCE(EXCLUDED.file_extn, file_extn), 
        "updated_at" = CURRENT_TIMESTAMP, 
        "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_kernel" (
        "code_notebook_kernel_id", "kernel_name", "description", "mime_type", "file_extn", 
        "elaboration", "governance", "created_at", "created_by", "updated_at", "updated_by", 
        "deleted_at", "deleted_by", "activity_log"
      ) VALUES (
        'AI LLM Prompt', 'Generative AI Large Language Model Prompt', NULL, 'text/plain', '.llm-prompt.txt',
        NULL, NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'), 
        NULL, NULL, NULL, NULL, NULL
      ) ON CONFLICT DO UPDATE SET  
        kernel_name = COALESCE(EXCLUDED.kernel_name, kernel_name), 
        description = COALESCE(EXCLUDED.description, description), 
        mime_type = COALESCE(EXCLUDED.mime_type, mime_type), 
        file_extn = COALESCE(EXCLUDED.file_extn, file_extn), 
        "updated_at" = CURRENT_TIMESTAMP, 
        "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_kernel" (
        "code_notebook_kernel_id", "kernel_name", "description", "mime_type", "file_extn", 
        "elaboration", "governance", "created_at", "created_by", "updated_at", "updated_by", 
        "deleted_at", "deleted_by", "activity_log"
      ) VALUES (
        'Text Asset (.puml)', 'Text Asset (.puml)', NULL, 'text/plain', '.puml',
        NULL, NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'), 
        NULL, NULL, NULL, NULL, NULL
      ) ON CONFLICT DO UPDATE SET  
        kernel_name = COALESCE(EXCLUDED.kernel_name, kernel_name), 
        description = COALESCE(EXCLUDED.description, description), 
        mime_type = COALESCE(EXCLUDED.mime_type, mime_type), 
        file_extn = COALESCE(EXCLUDED.file_extn, file_extn), 
        "updated_at" = CURRENT_TIMESTAMP, 
        "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_kernel" (
        "code_notebook_kernel_id", "kernel_name", "description", "mime_type", "file_extn", 
        "elaboration", "governance", "created_at", "created_by", "updated_at", "updated_by", 
        "deleted_at", "deleted_by", "activity_log"
      ) VALUES (
        'Text Asset (.rs)', 'Text Asset (.rs)', NULL, 'text/plain', '.rs',
        NULL, NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'), 
        NULL, NULL, NULL, NULL, NULL
      ) ON CONFLICT DO UPDATE SET  
        kernel_name = COALESCE(EXCLUDED.kernel_name, kernel_name), 
        description = COALESCE(EXCLUDED.description, description), 
        mime_type = COALESCE(EXCLUDED.mime_type, mime_type), 
        file_extn = COALESCE(EXCLUDED.file_extn, file_extn), 
        "updated_at" = CURRENT_TIMESTAMP, 
        "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');



-- Execute migration cell content directly (like working version)

-- Service tables DDL would go here
-- This is equivalent to the original v001_once_initialDDL method

CREATE TABLE IF NOT EXISTS surveilr_table_size (
    table_name TEXT PRIMARY KEY,
    table_size_mb REAL
);

DELETE FROM surveilr_table_size;
INSERT INTO surveilr_table_size (table_name, table_size_mb)
SELECT name, 
       ROUND(SUM(pgsize) / (1024.0 * 1024), 2)
FROM dbstat
GROUP BY name;

INSERT INTO "ur_ingest_resource_path_match_rule" ("ur_ingest_resource_path_match_rule_id", "namespace", "regex", "flags", "nature", "priority", "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log") VALUES ('ignore .git and node_modules paths', 'default', '/(.git|node_modules)/', 'IGNORE_RESOURCE', NULL, NULL, 'Ignore any entry with `/.git/` or `/node_modules/` in the path.', NULL, CURRENT_TIMESTAMP, 'SYSTEM', NULL, NULL, NULL, NULL, NULL) ON CONFLICT(ur_ingest_resource_path_match_rule_id) DO NOTHING;

INSERT INTO "ur_ingest_resource_path_match_rule" ("ur_ingest_resource_path_match_rule_id", "namespace", "regex", "flags", "nature", "priority", "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log") VALUES ('typical ingestion extensions', 'default', '(?i)\.(?P<nature>md|mdx|html|json|jsonc|puml|txt|toml|yml|yaml|xml|tap|csv|tsv|ssv|psv|tm7|rb|ps1|php|java|ods|doc|pptx|ppt|xlsx|xls)$', 'CONTENT_ACQUIRABLE', '?P<nature>', NULL, 'Ingest the content for text and structured data extensions (md, mdx, html, json, jsonc, puml, txt, toml, yml, xml, tap, csv, tsv, ssv, psv, tm7). Assume the nature is the same as the extension.', NULL, (CURRENT_TIMESTAMP), NULL, NULL, NULL, NULL, NULL, NULL) ON CONFLICT DO UPDATE SET  ur_ingest_resource_path_match_rule_id = COALESCE(EXCLUDED.ur_ingest_resource_path_match_rule_id, ur_ingest_resource_path_match_rule_id), namespace = COALESCE(EXCLUDED.namespace, namespace), regex = COALESCE(EXCLUDED.regex, regex), flags = COALESCE(EXCLUDED.flags, flags), description = COALESCE(EXCLUDED.description, description), "updated_at" = CURRENT_TIMESTAMP, "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "ur_ingest_resource_path_match_rule" ("ur_ingest_resource_path_match_rule_id", "namespace", "regex", "flags", "nature", "priority", "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log") VALUES ('surveilr-[NATURE] style capturable executable', 'default', 'surveilr\[(?P<nature>[^\]]*)\]', 'CAPTURABLE_EXECUTABLE', '?P<nature>', NULL, 'Any entry with `surveilr-[XYZ]` in the path will be treated as a capturable executable extracting `XYZ` as the nature', NULL, (CURRENT_TIMESTAMP), NULL, NULL, NULL, NULL, NULL, NULL) ON CONFLICT DO UPDATE SET  ur_ingest_resource_path_match_rule_id = COALESCE(EXCLUDED.ur_ingest_resource_path_match_rule_id, ur_ingest_resource_path_match_rule_id), namespace = COALESCE(EXCLUDED.namespace, namespace), regex = COALESCE(EXCLUDED.regex, regex), flags = COALESCE(EXCLUDED.flags, flags), description = COALESCE(EXCLUDED.description, description), "updated_at" = CURRENT_TIMESTAMP, "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "ur_ingest_resource_path_match_rule" ("ur_ingest_resource_path_match_rule_id", "namespace", "regex", "flags", "nature", "priority", "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log") VALUES ('surveilr-SQL capturable executable', 'default', 'surveilr-SQL', 'CAPTURABLE_EXECUTABLE | CAPTURABLE_SQL', NULL, NULL, 'Any entry with surveilr-SQL in the path will be treated as a capturable SQL executable and allow execution of the SQL', NULL, (CURRENT_TIMESTAMP), NULL, NULL, NULL, NULL, NULL, NULL) ON CONFLICT DO UPDATE SET  ur_ingest_resource_path_match_rule_id = COALESCE(EXCLUDED.ur_ingest_resource_path_match_rule_id, ur_ingest_resource_path_match_rule_id), namespace = COALESCE(EXCLUDED.namespace, namespace), regex = COALESCE(EXCLUDED.regex, regex), flags = COALESCE(EXCLUDED.flags, flags), description = COALESCE(EXCLUDED.description, description), "updated_at" = CURRENT_TIMESTAMP, "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "ur_ingest_resource_path_match_rule" ("ur_ingest_resource_path_match_rule_id", "namespace", "regex", "flags", "nature", "priority", "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log") VALUES ('pdf-docx-transform-metadata', 'default', '(?i)\.(?P<nature>pdf|docx)$', 'CONTENT_ACQUIRABLE | CONTENT_ACQUIRABLE_TRANSFORM_MARKITDOWN | CONTENT_ACQUIRABLE_METADATA', '?P<nature>', '1', 'PDF and DOCX documents with full transformation and metadata extraction', NULL, (CURRENT_TIMESTAMP), NULL, NULL, NULL, NULL, NULL, NULL) ON CONFLICT DO UPDATE SET  ur_ingest_resource_path_match_rule_id = COALESCE(EXCLUDED.ur_ingest_resource_path_match_rule_id, ur_ingest_resource_path_match_rule_id), namespace = COALESCE(EXCLUDED.namespace, namespace), regex = COALESCE(EXCLUDED.regex, regex), flags = COALESCE(EXCLUDED.flags, flags), description = COALESCE(EXCLUDED.description, description), "updated_at" = CURRENT_TIMESTAMP, "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "ur_ingest_resource_path_match_rule" ("ur_ingest_resource_path_match_rule_id", "namespace", "regex", "flags", "nature", "priority", "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log") VALUES ('images-metadata', 'default', '(?i)\.(?P<nature>jpg|jpeg|png|gif|bmp|tiff|svg|webp)$', 'CONTENT_ACQUIRABLE | CONTENT_ACQUIRABLE_METADATA', '?P<nature>', '2', 'Images with metadata extraction', NULL, (CURRENT_TIMESTAMP), NULL, NULL, NULL, NULL, NULL, NULL) ON CONFLICT DO UPDATE SET  ur_ingest_resource_path_match_rule_id = COALESCE(EXCLUDED.ur_ingest_resource_path_match_rule_id, ur_ingest_resource_path_match_rule_id), namespace = COALESCE(EXCLUDED.namespace, namespace), regex = COALESCE(EXCLUDED.regex, regex), flags = COALESCE(EXCLUDED.flags, flags), description = COALESCE(EXCLUDED.description, description), "updated_at" = CURRENT_TIMESTAMP, "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "ur_ingest_resource_path_match_rule" ("ur_ingest_resource_path_match_rule_id", "namespace", "regex", "flags", "nature", "priority", "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log") VALUES ('media-metadata', 'default', '(?i)\.(?P<nature>mp4|mp3)$', 'CONTENT_ACQUIRABLE | CONTENT_ACQUIRABLE_METADATA', '?P<nature>', '3', 'Media files with metadata extraction', NULL, (CURRENT_TIMESTAMP), NULL, NULL, NULL, NULL, NULL, NULL) ON CONFLICT DO UPDATE SET  ur_ingest_resource_path_match_rule_id = COALESCE(EXCLUDED.ur_ingest_resource_path_match_rule_id, ur_ingest_resource_path_match_rule_id), namespace = COALESCE(EXCLUDED.namespace, namespace), regex = COALESCE(EXCLUDED.regex, regex), flags = COALESCE(EXCLUDED.flags, flags), description = COALESCE(EXCLUDED.description, description), "updated_at" = CURRENT_TIMESTAMP, "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "ur_ingest_resource_path_match_rule" ("ur_ingest_resource_path_match_rule_id", "namespace", "regex", "flags", "nature", "priority", "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log") VALUES ('jsonl-content-replace', 'default', '(?i)(\.jsonl$|\.surveilr\[(?P<service>singer|meltano|airbyte|jsonl)\]\.)', 'CONTENT_ACQUIRABLE | CONTENT_REPLACE_JSON_LINES', NULL, '4', 'JSONL files and service-specific emitters for line-by-line JSON ingestion', NULL, (CURRENT_TIMESTAMP), NULL, NULL, NULL, NULL, NULL, NULL) ON CONFLICT DO UPDATE SET  ur_ingest_resource_path_match_rule_id = COALESCE(EXCLUDED.ur_ingest_resource_path_match_rule_id, ur_ingest_resource_path_match_rule_id), namespace = COALESCE(EXCLUDED.namespace, namespace), regex = COALESCE(EXCLUDED.regex, regex), flags = COALESCE(EXCLUDED.flags, flags), description = COALESCE(EXCLUDED.description, description), "updated_at" = CURRENT_TIMESTAMP, "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "ur_ingest_resource_path_match_rule" ("ur_ingest_resource_path_match_rule_id", "namespace", "regex", "flags", "nature", "priority", "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log") VALUES ('archive-files-basic', 'default', '(?i)\.(?P<nature>zip)$', 'CONTENT_ACQUIRABLE | CONTENT_ACQUIRABLE_METADATA', '?P<nature>', NULL, 'Archive files with metadata extraction', NULL, (CURRENT_TIMESTAMP), NULL, NULL, NULL, NULL, NULL, NULL) ON CONFLICT DO UPDATE SET  ur_ingest_resource_path_match_rule_id = COALESCE(EXCLUDED.ur_ingest_resource_path_match_rule_id, ur_ingest_resource_path_match_rule_id), namespace = COALESCE(EXCLUDED.namespace, namespace), regex = COALESCE(EXCLUDED.regex, regex), flags = COALESCE(EXCLUDED.flags, flags), description = COALESCE(EXCLUDED.description, description), "updated_at" = CURRENT_TIMESTAMP, "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

;

INSERT INTO "ur_ingest_resource_path_rewrite_rule" (
          "ur_ingest_resource_path_rewrite_rule_id", "namespace", "regex", "replace", "priority", 
          "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", 
          "deleted_at", "deleted_by", "activity_log"
        ) VALUES (
          '.plantuml -> .puml', 'default', '(\\.plantuml)$', '.puml', NULL, 'Treat .plantuml as .puml files',
          NULL, CURRENT_TIMESTAMP, 'SYSTEM', NULL, NULL, NULL, NULL, NULL
        ) ON CONFLICT(ur_ingest_resource_path_rewrite_rule_id) DO NOTHING;

INSERT INTO "ur_ingest_resource_path_rewrite_rule" (
          "ur_ingest_resource_path_rewrite_rule_id", "namespace", "regex", "replace", "priority", 
          "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", 
          "deleted_at", "deleted_by", "activity_log"
        ) VALUES (
          '.text -> .txt', 'default', '(\\.text)$', '.txt', NULL, 'Treat .text as .txt files',
          NULL, CURRENT_TIMESTAMP, 'SYSTEM', NULL, NULL, NULL, NULL, NULL
        ) ON CONFLICT(ur_ingest_resource_path_rewrite_rule_id) DO NOTHING;

INSERT INTO "ur_ingest_resource_path_rewrite_rule" (
          "ur_ingest_resource_path_rewrite_rule_id", "namespace", "regex", "replace", "priority", 
          "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", 
          "deleted_at", "deleted_by", "activity_log"
        ) VALUES (
          '.yaml -> .yml', 'default', '(\\.yaml)$', '.yml', NULL, 'Treat .yaml as .yml files',
          NULL, CURRENT_TIMESTAMP, 'SYSTEM', NULL, NULL, NULL, NULL, NULL
        ) ON CONFLICT(ur_ingest_resource_path_rewrite_rule_id) DO NOTHING;

INSERT INTO "ur_ingest_resource_path_rewrite_rule" (
          "ur_ingest_resource_path_rewrite_rule_id", "namespace", "regex", "replace", "priority", 
          "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", 
          "deleted_at", "deleted_by", "activity_log"
        ) VALUES (
          '.ndjson -> .jsonl', 'default', '(\\.ndjson)$', '.jsonl', NULL, 'Treat .ndjson as .jsonl files',
          NULL, CURRENT_TIMESTAMP, 'SYSTEM', NULL, NULL, NULL, NULL, NULL
        ) ON CONFLICT(ur_ingest_resource_path_rewrite_rule_id) DO NOTHING;

;

INSERT INTO "party_type" (
          "party_type_id", "code", "value", "created_at", "created_by", "updated_at", "updated_by", 
          "deleted_at", "deleted_by", "activity_log"
        ) VALUES (
          '01' || upper(substr(hex(randomblob(10)), 1, 25)), 'ORGANIZATION', 'Organization', 
          NULL, NULL, NULL, NULL, NULL, NULL, NULL
        ) ON CONFLICT DO NOTHING;

INSERT INTO "party_type" (
          "party_type_id", "code", "value", "created_at", "created_by", "updated_at", "updated_by", 
          "deleted_at", "deleted_by", "activity_log"
        ) VALUES (
          '01' || upper(substr(hex(randomblob(10)), 1, 25)), 'PERSON', 'Person', 
          NULL, NULL, NULL, NULL, NULL, NULL, NULL
        ) ON CONFLICT DO NOTHING;

;

INSERT INTO "orchestration_nature" (
          "orchestration_nature_id", "nature", "elaboration", "created_at", "created_by", 
          "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log"
        ) VALUES (
          'surveilr-transform-csv', 'Transform CSV', NULL, CURRENT_TIMESTAMP, 'SYSTEM', 
          NULL, NULL, NULL, NULL, NULL
        ) ON CONFLICT(orchestration_nature_id) DO NOTHING;

INSERT INTO "orchestration_nature" (
          "orchestration_nature_id", "nature", "elaboration", "created_at", "created_by", 
          "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log"
        ) VALUES (
          'surveilr-transform-xml', 'Transform XML', NULL, CURRENT_TIMESTAMP, 'SYSTEM', 
          NULL, NULL, NULL, NULL, NULL
        ) ON CONFLICT(orchestration_nature_id) DO NOTHING;

INSERT INTO "orchestration_nature" (
          "orchestration_nature_id", "nature", "elaboration", "created_at", "created_by", 
          "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log"
        ) VALUES (
          'surveilr-transform-html', 'Transform HTML', NULL, CURRENT_TIMESTAMP, 'SYSTEM', 
          NULL, NULL, NULL, NULL, NULL
        ) ON CONFLICT(orchestration_nature_id) DO NOTHING;

;

INSERT INTO "uniform_resource_graph" ("name", "elaboration") VALUES ('filesystem', '{}') ON CONFLICT(name) DO NOTHING;

INSERT INTO "uniform_resource_graph" ("name", "elaboration") VALUES ('imap', '{}') ON CONFLICT(name) DO NOTHING;

INSERT INTO "uniform_resource_graph" ("name", "elaboration") VALUES ('osquery-ms', '{}') ON CONFLICT(name) DO NOTHING;

INSERT INTO "uniform_resource_graph" ("name", "elaboration") VALUES ('snmp', '{}') ON CONFLICT(name) DO NOTHING;

INSERT INTO "osquery_policy" (
        "osquery_policy_id", "policy_group", "policy_name", "osquery_code", 
        "policy_description", "policy_pass_label", "policy_fail_label", 
        "policy_pass_remarks", "policy_fail_remarks", "osquery_platforms",
        "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log"
      ) VALUES (
        '01K552HX48BFWENNVTR65S15WR', NULL, 'Ad tracking is limited (macOS)', 'SELECT CASE WHEN EXISTS (SELECT 1 FROM managed_policies WHERE domain=''com.apple.AdLib'' AND name=''forceLimitAdTracking'' AND value=''1'' LIMIT 1) THEN ''true'' ELSE ''false'' END AS policy_result;',
        'Checks that a mobile device management (MDM) solution configures the Mac to limit advertisement tracking.', 'Pass', 'Fail',
        NULL, 'Contact your IT administrator to ensure your Mac is receiving a profile that disables advertisement tracking.', '["darwin"]',
        NULL, NULL, NULL, NULL, NULL, NULL, NULL
      ) ON CONFLICT DO NOTHING;

INSERT INTO "osquery_policy" (
        "osquery_policy_id", "policy_group", "policy_name", "osquery_code", 
        "policy_description", "policy_pass_label", "policy_fail_label", 
        "policy_pass_remarks", "policy_fail_remarks", "osquery_platforms",
        "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log"
      ) VALUES (
        '01K552HX48BZJTYTY4BWF8VFPA', NULL, 'Antivirus healthy (Linux)', 'SELECT score FROM (SELECT CASE WHEN COUNT(*) = 2 THEN ''true'' ELSE ''false'' END AS score FROM processes WHERE (name = ''clamd'') OR (name = ''freshclam'')) WHERE score = ''true'';',
        'Checks that both ClamAV''s daemon and its updater service (freshclam) are running.', 'Pass', 'Fail',
        NULL, 'Ensure ClamAV and Freshclam are installed and running.', '["linux","windows","darwin"]',
        NULL, NULL, NULL, NULL, NULL, NULL, NULL
      ) ON CONFLICT DO NOTHING;

INSERT INTO "osquery_policy" (
        "osquery_policy_id", "policy_group", "policy_name", "osquery_code", 
        "policy_description", "policy_pass_label", "policy_fail_label", 
        "policy_pass_remarks", "policy_fail_remarks", "osquery_platforms",
        "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log"
      ) VALUES (
        '01K552HX48B134KZC95RE3A66K', NULL, 'Antivirus healthy (macOS)', 'SELECT score FROM (SELECT case when COUNT(*) = 2 then 1 ELSE 0 END AS score FROM plist WHERE (key = ''CFBundleShortVersionString'' AND path = ''/Library/Apple/System/Library/CoreServices/XProtect.bundle/Contents/Info.plist'' AND value>=2162) OR (key = ''CFBundleShortVersionString'' AND path = ''/Library/Apple/System/Library/CoreServices/MRT.app/Contents/Info.plist'' and value>=1.93)) WHERE score == 1;',
        'Checks the version of Malware Removal Tool (MRT) and the built-in macOS AV (Xprotect). Replace version numbers with the latest version regularly.', 'Pass', 'Fail',
        NULL, 'To enable automatic security definition updates, on the failing device, select System Preferences > Software Update > Advanced > Turn on Install system data files and security updates.', '["darwin"]',
        NULL, NULL, NULL, NULL, NULL, NULL, NULL
      ) ON CONFLICT DO NOTHING;

INSERT INTO "osquery_policy" (
        "osquery_policy_id", "policy_group", "policy_name", "osquery_code", 
        "policy_description", "policy_pass_label", "policy_fail_label", 
        "policy_pass_remarks", "policy_fail_remarks", "osquery_platforms",
        "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log"
      ) VALUES (
        '01K552HX48CYYWY1H35C5F1KFK', NULL, 'Antivirus healthy (Windows)', 'SELECT 1 from windows_security_center wsc CROSS JOIN windows_security_products wsp WHERE antivirus = ''Good'' AND type = ''Antivirus'' AND signatures_up_to_date=1;',
        'Checks the status of antivirus and signature updates from the Windows Security Center.', 'Pass', 'Fail',
        NULL, 'Ensure Windows Defender or your third-party antivirus is running, up to date, and visible in the Windows Security Center.', '["windows"]',
        NULL, NULL, NULL, NULL, NULL, NULL, NULL
      ) ON CONFLICT DO NOTHING;

INSERT INTO "osquery_policy" (
        "osquery_policy_id", "policy_group", "policy_name", "osquery_code", 
        "policy_description", "policy_pass_label", "policy_fail_label", 
        "policy_pass_remarks", "policy_fail_remarks", "osquery_platforms",
        "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log"
      ) VALUES (
        '01K552HX484MQRBGR5NEVZ08BS', NULL, 'Automatic installation of application updates is enabled (macOS)', 'SELECT 1 FROM managed_policies WHERE domain=''com.apple.SoftwareUpdate'' AND name=''AutomaticallyInstallAppUpdates'' AND value=1 LIMIT 1;',
        'Checks that a mobile device management (MDM) solution configures the Mac to automatically install updates to App Store applications.', 'Pass', 'Fail',
        NULL, 'Contact your IT administrator to ensure your Mac is receiving a profile that enables automatic installation of application updates.', '["darwin"]',
        NULL, NULL, NULL, NULL, NULL, NULL, NULL
      ) ON CONFLICT DO NOTHING;

INSERT INTO "osquery_policy" (
        "osquery_policy_id", "policy_group", "policy_name", "osquery_code", 
        "policy_description", "policy_pass_label", "policy_fail_label", 
        "policy_pass_remarks", "policy_fail_remarks", "osquery_platforms",
        "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log"
      ) VALUES (
        '01K552HX48VXNRT8Q4FCE1X4QA', NULL, 'Automatic installation of operating system updates is enabled (macOS)', 'SELECT 1 FROM managed_policies WHERE domain=''com.apple.SoftwareUpdate'' AND name=''AutomaticallyInstallMacOSUpdates'' AND value=1 LIMIT 1;',
        'Checks that a mobile device management (MDM) solution configures the Mac to automatically install operating system updates.', 'Pass', 'Fail',
        NULL, 'Contact your IT administrator to ensure your Mac is receiving a profile that enables automatic installation of operating system updates.', '["darwin"]',
        NULL, NULL, NULL, NULL, NULL, NULL, NULL
      ) ON CONFLICT DO NOTHING;

INSERT INTO "osquery_policy" (
        "osquery_policy_id", "policy_group", "policy_name", "osquery_code", 
        "policy_description", "policy_pass_label", "policy_fail_label", 
        "policy_pass_remarks", "policy_fail_remarks", "osquery_platforms",
        "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log"
      ) VALUES (
        '01K552HX48NFHXP6Y990F22M7F', NULL, 'Ensure ''Minimum password length'' is set to ''14 or more characters''', 'SELECT 1 FROM security_profile_info WHERE minimum_password_length >= 14;',
        'This policy setting determines the least number of characters that make up a password for a user account.', 'Pass', 'Fail',
        NULL, 'Automatic method:
Ask your system administrator to establish the recommended configuration via GP, set the following UI path to 14 or more characters
''Computer ConfigurationPoliciesWindows SettingsSecurity SettingsAccount PoliciesPassword PolicyMinimum password length''', '["windows"]',
        NULL, NULL, NULL, NULL, NULL, NULL, NULL
      ) ON CONFLICT DO NOTHING;



-- Web UI auto-generation and navigation

-- Auto-generate console content for all tables and views
-- This recreates the original auto-generation system using Drizzle

-- Delete existing auto-generated files
DELETE FROM sqlpage_files WHERE path like 'console/content/table/%.auto.sql';
DELETE FROM sqlpage_files WHERE path like 'console/content/view/%.auto.sql';

-- Generate table browser pages for every table
INSERT OR REPLACE INTO sqlpage_files (path, contents)
  SELECT
      'console/content/table/' || name || '.auto.sql',
      'SELECT ' || quote('dynamic') || ' AS component, sqlpage.run_sql(' || quote('shell/shell.sql') || ') AS properties;

        SELECT ' || quote('breadcrumb') || ' AS component;
        SELECT ''Home'' as title,sqlpage.environment_variable(''SQLPAGE_SITE_PREFIX'') || ''/'' AS link;
        SELECT ''Console'' as title,sqlpage.environment_variable(''SQLPAGE_SITE_PREFIX'') || ''/console'' AS link;
        SELECT ''Content'' as title,sqlpage.environment_variable(''SQLPAGE_SITE_PREFIX'') || ''/console/content'' AS link;
        SELECT ''' || name  || ' table'' as title, ''#'' AS link;

        SELECT ' || quote('title') || ' AS component, ''' || name || ' (table) Content'' as contents;

        SET total_rows = (SELECT COUNT(*) FROM ' || name || ');
        SET limit = COALESCE($limit, 50);
        SET offset = COALESCE($offset, 0);
        SET total_pages = ($total_rows + $limit - 1) / $limit;
        SET current_page = ($offset / $limit) + 1;

        SELECT ''text'' AS component, ''[' || name || ' (table) Schema](console/info-schema/table.sql?name=' || name || '&stats=yes)'' AS contents_md;
        
        SELECT ''text'' AS component,
          ''- Start Row: '' || $offset || ''
'' ||
          ''- Rows per Page: '' || $limit || ''
'' ||
          ''- Total Rows: '' || $total_rows || ''
'' ||
          ''- Current Page: '' || $current_page || ''
'' ||
          ''- Total Pages: '' || $total_pages as contents_md
        WHERE $stats IS NOT NULL;

        -- Display table with pagination
        SELECT ' || quote('table') || ' AS component,
              TRUE AS sort,
              TRUE AS search,
              TRUE AS hover,
              TRUE AS striped_rows,
              TRUE AS small;
              
        SELECT * FROM ' || name || '
        LIMIT $limit
        OFFSET $offset;

      SELECT ''text'' AS component,
          (SELECT CASE WHEN $current_page > 1 THEN ''[Previous](?limit='' || $limit || ''&offset='' || ($offset - $limit) || '')'' ELSE '''' END) || '' '' ||
          ''(Page '' || $current_page || '' of '' || $total_pages || '') '' ||
          (SELECT CASE WHEN $current_page < $total_pages THEN ''[Next](?limit='' || $limit || ''&offset='' || ($offset + $limit) || '')'' ELSE '''' END)
          AS contents_md;'
  FROM sqlite_master 
  WHERE type = 'table' 
    AND name NOT LIKE 'sqlite_%' 
    AND name NOT IN ('sqlpage_files', 'sqlpage_aide_navigation');

-- Generate view browser pages for every view
INSERT OR REPLACE INTO sqlpage_files (path, contents)
  SELECT
      'console/content/view/' || name || '.auto.sql',
      'SELECT ' || quote('dynamic') || ' AS component, sqlpage.run_sql(' || quote('shell/shell.sql') || ') AS properties;

        SELECT ' || quote('breadcrumb') || ' AS component;
        SELECT ''Home'' as title,sqlpage.environment_variable(''SQLPAGE_SITE_PREFIX'') || ''/'' AS link;
        SELECT ''Console'' as title,sqlpage.environment_variable(''SQLPAGE_SITE_PREFIX'') || ''/console'' AS link;
        SELECT ''Content'' as title,sqlpage.environment_variable(''SQLPAGE_SITE_PREFIX'') || ''/console/content'' AS link;
        SELECT ''' || name  || ' view'' as title, ''#'' AS link;

        SELECT ' || quote('title') || ' AS component, ''' || name || ' (view) Content'' as contents;

        SET total_rows = (SELECT COUNT(*) FROM ' || name || ');
        SET limit = COALESCE($limit, 50);
        SET offset = COALESCE($offset, 0);
        SET total_pages = ($total_rows + $limit - 1) / $limit;
        SET current_page = ($offset / $limit) + 1;

        SELECT ''text'' AS component, ''[' || name || ' (view) Schema](console/info-schema/view.sql?name=' || name || '&stats=yes)'' AS contents_md;
        
        SELECT ''text'' AS component,
          ''- Start Row: '' || $offset || ''
'' ||
          ''- Rows per Page: '' || $limit || ''
'' ||
          ''- Total Rows: '' || $total_rows || ''
'' ||
          ''- Current Page: '' || $current_page || ''
'' ||
          ''- Total Pages: '' || $total_pages as contents_md
        WHERE $stats IS NOT NULL;

        -- Display view with pagination
        SELECT ' || quote('table') || ' AS component,
              TRUE AS sort,
              TRUE AS search,
              TRUE AS hover,
              TRUE AS striped_rows,
              TRUE AS small;
              
        SELECT * FROM ' || name || '
        LIMIT $limit
        OFFSET $offset;

        SELECT ''text'' AS component,
            (SELECT CASE WHEN $current_page > 1 THEN ''[Previous](?limit='' || $limit || ''&offset='' || ($offset - $limit) || '')'' ELSE '''' END) || '' '' ||
            ''(Page '' || $current_page || '' of '' || $total_pages || '') '' ||
            (SELECT CASE WHEN $current_page < $total_pages THEN ''[Next](?limit='' || $limit || ''&offset='' || ($offset + $limit) || '')'' ELSE '''' END)
            AS contents_md;'
  FROM sqlite_master 
  WHERE type = 'view';

-- Generate redirect files from .sql to .auto.sql
INSERT OR IGNORE INTO sqlpage_files (path, contents)
  SELECT
      'console/content/table/' || name || '.sql',
      'SELECT ''redirect'' AS component,sqlpage.environment_variable(''SQLPAGE_SITE_PREFIX'') || ''/console/content/table/' || name || '.auto.sql'' AS link WHERE $stats IS NULL;
      SELECT ''redirect'' AS component,sqlpage.environment_variable(''SQLPAGE_SITE_PREFIX'') || ''/console/content/table/' || name || '.auto.sql?stats='' || $stats AS link WHERE $stats IS NOT NULL;'
  FROM sqlite_master 
  WHERE type = 'table' 
    AND name NOT LIKE 'sqlite_%' 
    AND name NOT IN ('sqlpage_files', 'sqlpage_aide_navigation');

INSERT OR IGNORE INTO sqlpage_files (path, contents)
  SELECT
      'console/content/view/' || name || '.sql',
      'SELECT ''redirect'' AS component,sqlpage.environment_variable(''SQLPAGE_SITE_PREFIX'') || ''/console/content/view/' || name || '.auto.sql'' AS link WHERE $stats IS NULL;
      SELECT ''redirect'' AS component,sqlpage.environment_variable(''SQLPAGE_SITE_PREFIX'') || ''/console/content/view/' || name || '.auto.sql?stats='' || $stats AS link WHERE $stats IS NOT NULL;'
  FROM sqlite_master 
  WHERE type = 'view';

INSERT INTO "sqlpage_aide_navigation" (
        "path", "caption", "namespace", "parent_path", "sibling_order", "url", 
        "title", "abbreviated_caption", "description", "elaboration"
      ) VALUES (
        'index.sql', 'Home', 'prime', NULL, 
        1, 'index.sql', 'Resource Surveillance State Database (RSSD)', NULL, 
        'Welcome to Resource Surveillance State Database (RSSD)', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        caption = EXCLUDED.caption,
        sibling_order = EXCLUDED.sibling_order,
        url = EXCLUDED.url,
        title = EXCLUDED.title,
        abbreviated_caption = EXCLUDED.abbreviated_caption,
        description = EXCLUDED.description,
        elaboration = EXCLUDED.elaboration;

INSERT INTO "sqlpage_aide_navigation" (
        "path", "caption", "namespace", "parent_path", "sibling_order", "url", 
        "title", "abbreviated_caption", "description", "elaboration"
      ) VALUES (
        'console/index.sql', 'RSSD Console', 'prime', 'index.sql', 
        999, 'console/index.sql', 'Resource Surveillance State Database (RSSD) Console', 'Console', 
        'Explore RSSD information schema, code notebooks, and SQLPage files', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        caption = EXCLUDED.caption,
        sibling_order = EXCLUDED.sibling_order,
        url = EXCLUDED.url,
        title = EXCLUDED.title,
        abbreviated_caption = EXCLUDED.abbreviated_caption,
        description = EXCLUDED.description,
        elaboration = EXCLUDED.elaboration;

INSERT INTO "sqlpage_aide_navigation" (
        "path", "caption", "namespace", "parent_path", "sibling_order", "url", 
        "title", "abbreviated_caption", "description", "elaboration"
      ) VALUES (
        'console/info-schema/index.sql', 'RSSD Information Schema', 'prime', 'console/index.sql', 
        1, 'console/info-schema/index.sql', NULL, 'Info Schema', 
        'Explore RSSD tables, columns, views, and other information schema documentation', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        caption = EXCLUDED.caption,
        sibling_order = EXCLUDED.sibling_order,
        url = EXCLUDED.url,
        title = EXCLUDED.title,
        abbreviated_caption = EXCLUDED.abbreviated_caption,
        description = EXCLUDED.description,
        elaboration = EXCLUDED.elaboration;

INSERT INTO "sqlpage_aide_navigation" (
        "path", "caption", "namespace", "parent_path", "sibling_order", "url", 
        "title", "abbreviated_caption", "description", "elaboration"
      ) VALUES (
        'console/sqlpage-files/index.sql', 'RSSD SQLPage Files', 'prime', 'console/index.sql', 
        3, 'console/sqlpage-files/index.sql', NULL, 'SQLPage Files', 
        'Explore RSSD SQLPage Files which govern the content of the web-UI', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        caption = EXCLUDED.caption,
        sibling_order = EXCLUDED.sibling_order,
        url = EXCLUDED.url,
        title = EXCLUDED.title,
        abbreviated_caption = EXCLUDED.abbreviated_caption,
        description = EXCLUDED.description,
        elaboration = EXCLUDED.elaboration;

INSERT INTO "sqlpage_aide_navigation" (
        "path", "caption", "namespace", "parent_path", "sibling_order", "url", 
        "title", "abbreviated_caption", "description", "elaboration"
      ) VALUES (
        'console/sqlpage-files/content.sql', 'RSSD Data Tables Content SQLPage Files', 'prime', 'console/index.sql', 
        3, 'console/sqlpage-files/content.sql', NULL, 'Content SQLPage Files', 
        'Explore auto-generated RSSD SQLPage Files which display content within tables', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        caption = EXCLUDED.caption,
        sibling_order = EXCLUDED.sibling_order,
        url = EXCLUDED.url,
        title = EXCLUDED.title,
        abbreviated_caption = EXCLUDED.abbreviated_caption,
        description = EXCLUDED.description,
        elaboration = EXCLUDED.elaboration;

INSERT INTO "sqlpage_aide_navigation" (
        "path", "caption", "namespace", "parent_path", "sibling_order", "url", 
        "title", "abbreviated_caption", "description", "elaboration"
      ) VALUES (
        'console/sqlpage-nav/index.sql', 'RSSD SQLPage Navigation', 'prime', 'console/index.sql', 
        3, 'console/sqlpage-nav/index.sql', NULL, 'SQLPage Navigation', 
        'See all the navigation entries for the web-UI; TODO: need to improve this to be able to get details for each navigation entry as a table', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        caption = EXCLUDED.caption,
        sibling_order = EXCLUDED.sibling_order,
        url = EXCLUDED.url,
        title = EXCLUDED.title,
        abbreviated_caption = EXCLUDED.abbreviated_caption,
        description = EXCLUDED.description,
        elaboration = EXCLUDED.elaboration;

INSERT INTO "sqlpage_aide_navigation" (
        "path", "caption", "namespace", "parent_path", "sibling_order", "url", 
        "title", "abbreviated_caption", "description", "elaboration"
      ) VALUES (
        'console/notebooks/index.sql', 'RSSD Code Notebooks', 'prime', 'console/index.sql', 
        2, 'console/notebooks/index.sql', NULL, 'Code Notebooks', 
        'Explore RSSD Code Notebooks which contain reusable SQL and other code blocks', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        caption = EXCLUDED.caption,
        sibling_order = EXCLUDED.sibling_order,
        url = EXCLUDED.url,
        title = EXCLUDED.title,
        abbreviated_caption = EXCLUDED.abbreviated_caption,
        description = EXCLUDED.description,
        elaboration = EXCLUDED.elaboration;

INSERT INTO "sqlpage_aide_navigation" (
        "path", "caption", "namespace", "parent_path", "sibling_order", "url", 
        "title", "abbreviated_caption", "description", "elaboration"
      ) VALUES (
        'console/migrations/index.sql', 'RSSD Lifecycle (migrations)', 'prime', 'console/index.sql', 
        2, 'console/migrations/index.sql', NULL, 'Migrations', 
        'Explore RSSD Migrations to determine what was executed and not', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        caption = EXCLUDED.caption,
        sibling_order = EXCLUDED.sibling_order,
        url = EXCLUDED.url,
        title = EXCLUDED.title,
        abbreviated_caption = EXCLUDED.abbreviated_caption,
        description = EXCLUDED.description,
        elaboration = EXCLUDED.elaboration;

INSERT INTO "sqlpage_aide_navigation" (
        "path", "caption", "namespace", "parent_path", "sibling_order", "url", 
        "title", "abbreviated_caption", "description", "elaboration"
      ) VALUES (
        'console/about.sql', 'Resource Surveillance Details', 'prime', 'console/index.sql', 
        2, 'console/about.sql', NULL, 'About', 
        'Detailed information about the underlying surveilr binary', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        caption = EXCLUDED.caption,
        sibling_order = EXCLUDED.sibling_order,
        url = EXCLUDED.url,
        title = EXCLUDED.title,
        abbreviated_caption = EXCLUDED.abbreviated_caption,
        description = EXCLUDED.description,
        elaboration = EXCLUDED.elaboration;

INSERT INTO "sqlpage_aide_navigation" (
        "path", "caption", "namespace", "parent_path", "sibling_order", "url", 
        "title", "abbreviated_caption", "description", "elaboration"
      ) VALUES (
        'console/statistics/index.sql', 'RSSD Statistics', 'prime', 'console/index.sql', 
        1, 'console/statistics/index.sql', NULL, 'Statistics', 
        'Explore RSSD tables, columns, views, and other information schema documentation', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        caption = EXCLUDED.caption,
        sibling_order = EXCLUDED.sibling_order,
        url = EXCLUDED.url,
        title = EXCLUDED.title,
        abbreviated_caption = EXCLUDED.abbreviated_caption,
        description = EXCLUDED.description,
        elaboration = EXCLUDED.elaboration;

INSERT INTO "sqlpage_aide_navigation" (
        "path", "caption", "namespace", "parent_path", "sibling_order", "url", 
        "title", "abbreviated_caption", "description", "elaboration"
      ) VALUES (
        'ur/index.sql', 'Uniform Resource', 'prime', 'index.sql', 
        1, 'ur/index.sql', NULL, NULL, 
        'Explore ingested resources', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        caption = EXCLUDED.caption,
        sibling_order = EXCLUDED.sibling_order,
        url = EXCLUDED.url,
        title = EXCLUDED.title,
        abbreviated_caption = EXCLUDED.abbreviated_caption,
        description = EXCLUDED.description,
        elaboration = EXCLUDED.elaboration;

INSERT INTO "sqlpage_aide_navigation" (
        "path", "caption", "namespace", "parent_path", "sibling_order", "url", 
        "title", "abbreviated_caption", "description", "elaboration"
      ) VALUES (
        'ur/info-schema.sql', 'Uniform Resource Tables and Views', 'prime', 'ur/index.sql', 
        99, 'ur/info-schema.sql', NULL, NULL, 
        'Information Schema documentation for ingested Uniform Resource database objects', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        caption = EXCLUDED.caption,
        sibling_order = EXCLUDED.sibling_order,
        url = EXCLUDED.url,
        title = EXCLUDED.title,
        abbreviated_caption = EXCLUDED.abbreviated_caption,
        description = EXCLUDED.description,
        elaboration = EXCLUDED.elaboration;

INSERT INTO "sqlpage_aide_navigation" (
        "path", "caption", "namespace", "parent_path", "sibling_order", "url", 
        "title", "abbreviated_caption", "description", "elaboration"
      ) VALUES (
        'ur/uniform-resource-files.sql', 'Uniform Resources (Files)', 'prime', 'ur/index.sql', 
        1, 'ur/uniform-resource-files.sql', NULL, NULL, 
        'Files ingested into the `uniform_resource` table', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        caption = EXCLUDED.caption,
        sibling_order = EXCLUDED.sibling_order,
        url = EXCLUDED.url,
        title = EXCLUDED.title,
        abbreviated_caption = EXCLUDED.abbreviated_caption,
        description = EXCLUDED.description,
        elaboration = EXCLUDED.elaboration;

INSERT INTO "sqlpage_aide_navigation" (
        "path", "caption", "namespace", "parent_path", "sibling_order", "url", 
        "title", "abbreviated_caption", "description", "elaboration"
      ) VALUES (
        'ur/uniform-resource-imap-account.sql', 'Uniform Resources (IMAP)', 'prime', 'ur/index.sql', 
        1, 'ur/uniform-resource-imap-account.sql', NULL, NULL, 
        'Easily access and view your emails with our Uniform Resource (IMAP) system. Ingested from various mail sources, this feature organizes and displays your messages directly in the Web UI, ensuring all your communications are available in one convenient place.', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        caption = EXCLUDED.caption,
        sibling_order = EXCLUDED.sibling_order,
        url = EXCLUDED.url,
        title = EXCLUDED.title,
        abbreviated_caption = EXCLUDED.abbreviated_caption,
        description = EXCLUDED.description,
        elaboration = EXCLUDED.elaboration;

INSERT INTO "sqlpage_aide_navigation" (
        "path", "caption", "namespace", "parent_path", "sibling_order", "url", 
        "title", "abbreviated_caption", "description", "elaboration"
      ) VALUES (
        'orchestration/index.sql', 'Orchestration', 'prime', 'index.sql', 
        1, 'orchestration/index.sql', NULL, NULL, 
        'Explore details about all orchestration', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        caption = EXCLUDED.caption,
        sibling_order = EXCLUDED.sibling_order,
        url = EXCLUDED.url,
        title = EXCLUDED.title,
        abbreviated_caption = EXCLUDED.abbreviated_caption,
        description = EXCLUDED.description,
        elaboration = EXCLUDED.elaboration;

INSERT INTO "sqlpage_aide_navigation" (
        "path", "caption", "namespace", "parent_path", "sibling_order", "url", 
        "title", "abbreviated_caption", "description", "elaboration"
      ) VALUES (
        'orchestration/info-schema.sql', 'Orchestration Tables and Views', 'prime', 'orchestration/index.sql', 
        99, 'orchestration/info-schema.sql', NULL, NULL, 
        'Information Schema documentation for orchestrated objects', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        caption = EXCLUDED.caption,
        sibling_order = EXCLUDED.sibling_order,
        url = EXCLUDED.url,
        title = EXCLUDED.title,
        abbreviated_caption = EXCLUDED.abbreviated_caption,
        description = EXCLUDED.description,
        elaboration = EXCLUDED.elaboration;

INSERT INTO "sqlpage_aide_navigation" (
        "path", "caption", "namespace", "parent_path", "sibling_order", "url", 
        "title", "abbreviated_caption", "description", "elaboration"
      ) VALUES (
        'docs/index.sql', 'Docs', 'prime', 'index.sql', 
        1, 'docs/index.sql', NULL, NULL, 
        'Explore surveilr functions and release notes', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        caption = EXCLUDED.caption,
        sibling_order = EXCLUDED.sibling_order,
        url = EXCLUDED.url,
        title = EXCLUDED.title,
        abbreviated_caption = EXCLUDED.abbreviated_caption,
        description = EXCLUDED.description,
        elaboration = EXCLUDED.elaboration;

INSERT INTO "sqlpage_aide_navigation" (
        "path", "caption", "namespace", "parent_path", "sibling_order", "url", 
        "title", "abbreviated_caption", "description", "elaboration"
      ) VALUES (
        'docs/release-notes.sql', 'Release Notes', 'prime', 'docs/index.sql', 
        99, 'docs/release-notes.sql', NULL, NULL, 
        'surveilr releases details', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        caption = EXCLUDED.caption,
        sibling_order = EXCLUDED.sibling_order,
        url = EXCLUDED.url,
        title = EXCLUDED.title,
        abbreviated_caption = EXCLUDED.abbreviated_caption,
        description = EXCLUDED.description,
        elaboration = EXCLUDED.elaboration;

INSERT INTO "sqlpage_aide_navigation" (
        "path", "caption", "namespace", "parent_path", "sibling_order", "url", 
        "title", "abbreviated_caption", "description", "elaboration"
      ) VALUES (
        'docs/functions.sql', 'SQL Functions', 'prime', 'docs/index.sql', 
        2, 'docs/functions.sql', NULL, NULL, 
        'surveilr specific SQLite functions for extensibilty', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        caption = EXCLUDED.caption,
        sibling_order = EXCLUDED.sibling_order,
        url = EXCLUDED.url,
        title = EXCLUDED.title,
        abbreviated_caption = EXCLUDED.abbreviated_caption,
        description = EXCLUDED.description,
        elaboration = EXCLUDED.elaboration;

-- Code notebook business logic views are now defined in ../universal/views.ts
-- Views will be created automatically by Drizzle ORM schema introspection
-- This ensures consistency between TypeScript definitions and SQL implementation

-- All code notebook views have been moved to ../universal/views.ts:
-- - code_notebook_cell_versions
-- - code_notebook_cell_latest  
-- - code_notebook_sql_cell_migratable_version
-- - code_notebook_sql_cell_migratable
-- - code_notebook_sql_cell_migratable_state
-- - code_notebook_sql_cell_migratable_not_executed
-- - code_notebook_migration_sql

-- Uniform Resource Graph views are now defined in ../universal/views.ts
-- Views will be created automatically by Drizzle ORM schema introspection
-- This ensures consistency between TypeScript definitions and SQL implementation

-- All graph views have been moved to ../universal/views.ts:
-- - imap_graph
-- - filesystem_graph;

-- code provenance: `ConsoleSqlPages.infoSchemaDDL` (file:///Users/macbook/Downloads/www.surveilr.com/lib/std/web-ui-content/console.ts)

-- console_information_schema_* are convenience views
-- to make it easier to work than pragma_table_info.
-- select 'test' into absolute_url;
DROP VIEW IF EXISTS console_information_schema_table;
CREATE VIEW console_information_schema_table AS

SELECT
    tbl.name AS table_name,
    col.name AS column_name,
    col.type AS data_type,
    CASE WHEN col.pk = 1 THEN 'Yes' ELSE 'No' END AS is_primary_key,
    CASE WHEN col."notnull" = 1 THEN 'Yes' ELSE 'No' END AS is_not_null,
    col.dflt_value AS default_value,
    'console/info-schema/table.sql?name=' || tbl.name || '&stats=yes' as info_schema_web_ui_path,
    '[Content](console/info-schema/table.sql?name=' || tbl.name || '&stats=yes)' as info_schema_link_abbrev_md,
    '[' || tbl.name || ' (table) Schema](console/info-schema/table.sql?name=' || tbl.name || '&stats=yes)' as info_schema_link_full_md,
    'console/content/table/' || tbl.name || '.sql?stats=yes' as content_web_ui_path,
    '[Content]($SITE_PREFIX_URL/console/content/table/' || tbl.name || '.sql?stats=yes)' as content_web_ui_link_abbrev_md,
    '[' || tbl.name || ' (table) Content](console/content/table/' || tbl.name || '.sql?stats=yes)' as content_web_ui_link_full_md,
    tbl.sql as sql_ddl
FROM sqlite_master tbl
JOIN pragma_table_info(tbl.name) col
WHERE tbl.type = 'table' AND tbl.name NOT LIKE 'sqlite_%';

-- Populate the table with view-specific information
DROP VIEW IF EXISTS console_information_schema_view;
CREATE VIEW console_information_schema_view AS
SELECT
    vw.name AS view_name,
    col.name AS column_name,
    col.type AS data_type,
    '/console/info-schema/view.sql?name=' || vw.name || '&stats=yes' as info_schema_web_ui_path,
    '[Content](console/info-schema/view.sql?name=' || vw.name || '&stats=yes)' as info_schema_link_abbrev_md,
    '[' || vw.name || ' (view) Schema](console/info-schema/view.sql?name=' || vw.name || '&stats=yes)' as info_schema_link_full_md,
    '/console/content/view/' || vw.name || '.sql?stats=yes' as content_web_ui_path,
    '[Content]($SITE_PREFIX_URL/console/content/view/' || vw.name || '.sql?stats=yes)' as content_web_ui_link_abbrev_md,
    '[' || vw.name || ' (view) Content](console/content/view/' || vw.name || '.sql?stats=yes)' as content_web_ui_link_full_md,
    vw.sql as sql_ddl
FROM sqlite_master vw
JOIN pragma_table_info(vw.name) col
WHERE vw.type = 'view' AND vw.name NOT LIKE 'sqlite_%';

DROP VIEW IF EXISTS console_content_tabular;
CREATE VIEW console_content_tabular AS
  SELECT 'table' as tabular_nature,
         table_name as tabular_name,
         info_schema_web_ui_path,
         info_schema_link_abbrev_md,
         info_schema_link_full_md,
         content_web_ui_path,
         content_web_ui_link_abbrev_md,
         content_web_ui_link_full_md
    FROM console_information_schema_table
  UNION ALL
  SELECT 'view' as tabular_nature,
         view_name as tabular_name,
         info_schema_web_ui_path,
         info_schema_link_abbrev_md,
         info_schema_link_full_md,
         content_web_ui_path,
         content_web_ui_link_abbrev_md,
         content_web_ui_link_full_md
    FROM console_information_schema_view;

-- Populate the table with table column foreign keys
DROP VIEW IF EXISTS console_information_schema_table_col_fkey;
CREATE VIEW console_information_schema_table_col_fkey AS
SELECT
    tbl.name AS table_name,
    f."from" AS column_name,
    f."from" || ' references ' || f."table" || '.' || f."to" AS foreign_key
FROM sqlite_master tbl
JOIN pragma_foreign_key_list(tbl.name) f
WHERE tbl.type = 'table' AND tbl.name NOT LIKE 'sqlite_%';

-- Populate the table with table column indexes
DROP VIEW IF EXISTS console_information_schema_table_col_index;
CREATE VIEW console_information_schema_table_col_index AS
SELECT
    tbl.name AS table_name,
    pi.name AS column_name,
    idx.name AS index_name
FROM sqlite_master tbl
JOIN pragma_index_list(tbl.name) idx
JOIN pragma_index_info(idx.name) pi
WHERE tbl.type = 'table' AND tbl.name NOT LIKE 'sqlite_%';

DROP VIEW IF EXISTS rssd_statistics_overview;
CREATE VIEW rssd_statistics_overview AS
SELECT 
    (SELECT ROUND(page_count * page_size / (1024.0 * 1024), 2) FROM pragma_page_count(), pragma_page_size()) AS db_size_mb,
    (SELECT ROUND(page_count * page_size / (1024.0 * 1024 * 1024), 4) FROM pragma_page_count(), pragma_page_size()) AS db_size_gb,
    (SELECT COUNT(*) FROM sqlite_master WHERE type = 'table') AS total_tables,
    (SELECT COUNT(*) FROM sqlite_master WHERE type = 'index') AS total_indexes,
    (SELECT SUM(tbl_rows) FROM (
        SELECT name, 
              (SELECT COUNT(*) FROM sqlite_master sm WHERE sm.type='table' AND sm.name=t.name) AS tbl_rows
        FROM sqlite_master t WHERE type='table'
    )) AS total_rows,
    (SELECT page_size FROM pragma_page_size()) AS page_size,
    (SELECT page_count FROM pragma_page_count()) AS total_pages;

CREATE TABLE IF NOT EXISTS surveilr_table_size (
    table_name TEXT PRIMARY KEY,
    table_size_mb REAL
);
DROP VIEW IF EXISTS rssd_table_statistic;
CREATE VIEW rssd_table_statistic AS
SELECT 
    m.name AS table_name,
    (SELECT COUNT(*) FROM pragma_table_info(m.name)) AS total_columns,
    (SELECT COUNT(*) FROM pragma_index_list(m.name)) AS total_indexes,
    (SELECT COUNT(*) FROM pragma_foreign_key_list(m.name)) AS foreign_keys,
    (SELECT COUNT(*) FROM pragma_table_info(m.name) WHERE pk != 0) AS primary_keys,
    (SELECT table_size_mb FROM surveilr_table_size WHERE table_name = m.name) AS table_size_mb
FROM sqlite_master m
WHERE m.type = 'table';

-- Drop and create the table for storing navigation entries
-- for testing only: DROP TABLE IF EXISTS sqlpage_aide_navigation;
CREATE TABLE IF NOT EXISTS sqlpage_aide_navigation (
    path TEXT NOT NULL, -- the "primary key" within namespace
    caption TEXT NOT NULL, -- for human-friendly general-purpose name
    namespace TEXT NOT NULL, -- if more than one navigation tree is required
    parent_path TEXT, -- for defining hierarchy
    sibling_order INTEGER, -- orders children within their parent(s)
    url TEXT, -- for supplying links, if different from path
    title TEXT, -- for full titles when elaboration is required, default to caption if NULL
    abbreviated_caption TEXT, -- for breadcrumbs and other "short" form, default to caption if NULL
    description TEXT, -- for elaboration or explanation
    elaboration TEXT, -- optional attributes for e.g. { "target": "__blank" }
    -- TODO: figure out why Rusqlite does not allow this but sqlite3 does
    -- CONSTRAINT fk_parent_path FOREIGN KEY (namespace, parent_path) REFERENCES sqlpage_aide_navigation(namespace, path),
    CONSTRAINT unq_ns_path UNIQUE (namespace, parent_path, path)
);
DELETE FROM sqlpage_aide_navigation WHERE path LIKE 'console/%';
DELETE FROM sqlpage_aide_navigation WHERE path LIKE 'index.sql';

-- all @navigation decorated entries are automatically added to this.navigation
INSERT INTO sqlpage_aide_navigation (namespace, parent_path, sibling_order, path, url, caption, abbreviated_caption, title, description,elaboration)
VALUES
    ('prime', NULL, 1, 'index.sql', 'index.sql', 'Home', NULL, 'Resource Surveillance State Database (RSSD)', 'Welcome to Resource Surveillance State Database (RSSD)', NULL),
    ('prime', 'index.sql', 999, 'console/index.sql', 'console/index.sql', 'RSSD Console', 'Console', 'Resource Surveillance State Database (RSSD) Console', 'Explore RSSD information schema, code notebooks, and SQLPage files', NULL),
    ('prime', 'console/index.sql', 1, 'console/info-schema/index.sql', 'console/info-schema/index.sql', 'RSSD Information Schema', 'Info Schema', NULL, 'Explore RSSD tables, columns, views, and other information schema documentation', NULL),
    ('prime', 'console/index.sql', 3, 'console/sqlpage-files/index.sql', 'console/sqlpage-files/index.sql', 'RSSD SQLPage Files', 'SQLPage Files', NULL, 'Explore RSSD SQLPage Files which govern the content of the web-UI', NULL),
    ('prime', 'console/index.sql', 3, 'console/sqlpage-files/content.sql', 'console/sqlpage-files/content.sql', 'RSSD Data Tables Content SQLPage Files', 'Content SQLPage Files', NULL, 'Explore auto-generated RSSD SQLPage Files which display content within tables', NULL),
    ('prime', 'console/index.sql', 3, 'console/sqlpage-nav/index.sql', 'console/sqlpage-nav/index.sql', 'RSSD SQLPage Navigation', 'SQLPage Navigation', NULL, 'See all the navigation entries for the web-UI; TODO: need to improve this to be able to get details for each navigation entry as a table', NULL),
    ('prime', 'console/index.sql', 2, 'console/notebooks/index.sql', 'console/notebooks/index.sql', 'RSSD Code Notebooks', 'Code Notebooks', NULL, 'Explore RSSD Code Notebooks which contain reusable SQL and other code blocks', NULL),
    ('prime', 'console/index.sql', 2, 'console/migrations/index.sql', 'console/migrations/index.sql', 'RSSD Lifecycle (migrations)', 'Migrations', NULL, 'Explore RSSD Migrations to determine what was executed and not', NULL),
    ('prime', 'console/index.sql', 2, 'console/about.sql', 'console/about.sql', 'Resource Surveillance Details', 'About', NULL, 'Detailed information about the underlying surveilr binary', NULL),
    ('prime', 'console/index.sql', 1, 'console/statistics/index.sql', 'console/statistics/index.sql', 'RSSD Statistics', 'Statistics', NULL, 'Explore RSSD tables, columns, views, and other information schema documentation', NULL),
    ('prime', 'console/index.sql', 5, 'console/behavior/index.sql', 'console/behavior/index.sql', 'Behavior Configuration', 'Behavior', NULL, 'Explore behavior configurations and presets used to drive application operations at runtime', NULL)
ON CONFLICT (namespace, parent_path, path)
DO UPDATE SET title = EXCLUDED.title, abbreviated_caption = EXCLUDED.abbreviated_caption, description = EXCLUDED.description, url = EXCLUDED.url, sibling_order = EXCLUDED.sibling_order;

INSERT OR REPLACE INTO code_notebook_cell (notebook_kernel_id, code_notebook_cell_id, notebook_name, cell_name, interpretable_code, interpretable_code_hash, description) VALUES (
  'SQL',
  'web-ui.auto_generate_console_content_tabular_sqlpage_files',
  'Web UI',
  'auto_generate_console_content_tabular_sqlpage_files',
  '      -- code provenance: `ConsoleSqlPages.infoSchemaContentDML` (file:///Users/macbook/Downloads/www.surveilr.com/lib/std/web-ui-content/console.ts)

      -- the "auto-generated" tables will be in ''*.auto.sql'' with redirects
      DELETE FROM sqlpage_files WHERE path like ''console/content/table/%.auto.sql'';
      DELETE FROM sqlpage_files WHERE path like ''console/content/view/%.auto.sql'';
      INSERT OR REPLACE INTO sqlpage_files (path, contents)
        SELECT
            ''console/content/'' || tabular_nature || ''/'' || tabular_name || ''.auto.sql'',
            ''SELECT ''''dynamic'''' AS component, sqlpage.run_sql(''''shell/shell.sql'''') AS properties;

              SELECT ''''breadcrumb'''' AS component;
              SELECT ''''Home'''' as title,sqlpage.environment_variable(''''SQLPAGE_SITE_PREFIX'''') || ''''/'''' AS link;
              SELECT ''''Console'''' as title,sqlpage.environment_variable(''''SQLPAGE_SITE_PREFIX'''') || ''''/console'''' AS link;
              SELECT ''''Content'''' as title,sqlpage.environment_variable(''''SQLPAGE_SITE_PREFIX'''') || ''''/console/content'''' AS link;
              SELECT '''''' || tabular_name  || '' '' || tabular_nature || '''''' as title, ''''#'''' AS link;

              SELECT ''''title'''' AS component, '''''' || tabular_name || '' ('' || tabular_nature || '') Content'''' as contents;

              SET total_rows = (SELECT COUNT(*) FROM '' || tabular_name || '');
              SET limit = COALESCE($limit, 50);
              SET offset = COALESCE($offset, 0);
              SET total_pages = ($total_rows + $limit - 1) / $limit;
              SET current_page = ($offset / $limit) + 1;

              SELECT ''''text'''' AS component, '''''' || info_schema_link_full_md || '''''' AS contents_md
              SELECT ''''text'''' AS component,
                ''''- Start Row: '''' || $offset || ''''
'''' ||
                ''''- Rows per Page: '''' || $limit || ''''
'''' ||
                ''''- Total Rows: '''' || $total_rows || ''''
'''' ||
                ''''- Current Page: '''' || $current_page || ''''
'''' ||
                ''''- Total Pages: '''' || $total_pages as contents_md
              WHERE $stats IS NOT NULL;

              -- Display uniform_resource table with pagination
              SELECT ''''table'''' AS component,
                    TRUE AS sort,
                    TRUE AS search,
                    TRUE AS hover,
                    TRUE AS striped_rows,
                    TRUE AS small;
            SELECT * FROM '' || tabular_name || ''
            LIMIT $limit
            OFFSET $offset;

            SELECT ''''text'''' AS component,
                (SELECT CASE WHEN $current_page > 1 THEN ''''[Previous](?limit='''' || $limit || ''''&offset='''' || ($offset - $limit) || '''')'''' ELSE '''''''' END) || '''' '''' ||
                ''''(Page '''' || $current_page || '''' of '''' || $total_pages || '''') '''' ||
                (SELECT CASE WHEN $current_page < $total_pages THEN ''''[Next](?limit='''' || $limit || ''''&offset='''' || ($offset + $limit) || '''')'''' ELSE '''''''' END)
                AS contents_md;''
        FROM console_content_tabular;

      INSERT OR IGNORE INTO sqlpage_files (path, contents)
        SELECT
            ''console/content/'' || tabular_nature || ''/'' || tabular_name || ''.sql'',
            ''SELECT ''''redirect'''' AS component,sqlpage.environment_variable(''''SQLPAGE_SITE_PREFIX'''') || ''''/console/content/'' || tabular_nature || ''/'' || tabular_name || ''.auto.sql'''' AS link WHERE $stats IS NULL;
'' ||
            ''SELECT ''''redirect'''' AS component,sqlpage.environment_variable(''''SQLPAGE_SITE_PREFIX'''') || ''''/console/content/'' || tabular_nature || ''/'' || tabular_name || ''.auto.sql?stats='''' || $stats AS link WHERE $stats IS NOT NULL;''
        FROM console_content_tabular;

      -- TODO: add ${this.upsertNavSQL(...)} if we want each of the above to be navigable through DB rows',
  'TODO',
  'A series of idempotent INSERT statements which will auto-generate "default" content for all tables and views'
);



-- Notebook cell INSERT statements (after kernels exist)

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GP7M143XJWOD', 'Documentation', 'rssd-init', 'Bootstrap SQL',
      NULL, '-- Complete bootstrap SQL generated using Drizzle ORM
-- Session state and views are generated at the top level of bootstrap
-- All business logic views are defined in ../universal/views.ts using Drizzle query builder', 'f3f0b4e4dec23397251e9a10f22bcff6c9dd37ec', 'Bootstrap SQL for history/documentation purposes',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GQG4EN6KELXW', 'SQL', 'ConstructionSqlNotebook', 'v001_once_initialDDL',
      NULL, '-- Service tables DDL would go here
-- This is equivalent to the original v001_once_initialDDL method', '87cdcbd0753d06c53a5064d164b7af3786423c30', 'Creates all service tables to initialize an RSSD (once_ pragma means it will only be run once in the database by surveilr)',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GQQHTVFN8F3X', 'SQL', 'ConstructionSqlNotebook', 'session_ephemeral_table',
      NULL, '-- Session state ephemeral table is created at the top level of bootstrap
-- This ensures it''s available for all subsequent operations', '57f63cd30d47d0ddd7b3342d4f66e5681a07acdb', 'Creates a session_state_ephemeral table for session arguments',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GRXMD794YNYZ', 'SQL', 'ConstructionSqlNotebook', 'surveilr_table_size',
      NULL, 'CREATE TABLE IF NOT EXISTS surveilr_table_size (
    table_name TEXT PRIMARY KEY,
    table_size_mb REAL
);

DELETE FROM surveilr_table_size;
INSERT INTO surveilr_table_size (table_name, table_size_mb)
SELECT name, 
       ROUND(SUM(pgsize) / (1024.0 * 1024), 2)
FROM dbstat
GROUP BY name;', 'c9cccd9cce30f7a471cd1d28e306a0324570c20f', 'Creates a surveilr_table_size to compute the sizes for individual tables for statistical purposes.',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GRLHN17KPEHZ', 'SQL', 'ConstructionSqlNotebook', 'v001_seedDML',
      NULL, 'INSERT INTO "ur_ingest_resource_path_match_rule" ("ur_ingest_resource_path_match_rule_id", "namespace", "regex", "flags", "nature", "priority", "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log") VALUES (''ignore .git and node_modules paths'', ''default'', ''/(.git|node_modules)/'', ''IGNORE_RESOURCE'', NULL, NULL, ''Ignore any entry with `/.git/` or `/node_modules/` in the path.'', NULL, CURRENT_TIMESTAMP, ''SYSTEM'', NULL, NULL, NULL, NULL, NULL) ON CONFLICT(ur_ingest_resource_path_match_rule_id) DO NOTHING;

INSERT INTO "ur_ingest_resource_path_match_rule" ("ur_ingest_resource_path_match_rule_id", "namespace", "regex", "flags", "nature", "priority", "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log") VALUES (''typical ingestion extensions'', ''default'', ''(?i)\.(?P<nature>md|mdx|html|json|jsonc|puml|txt|toml|yml|yaml|xml|owl|tap|csv|tsv|ssv|psv|tm7|rb|ps1|php|java|ods|doc|pptx|ppt|xlsx|xls)$'', ''CONTENT_ACQUIRABLE'', ''?P<nature>'', NULL, ''Ingest the content for text and structured data extensions (md, mdx, html, json, jsonc, puml, txt, toml, yml, xml, tap, csv, tsv, ssv, psv, tm7). Assume the nature is the same as the extension.'', NULL, (CURRENT_TIMESTAMP), NULL, NULL, NULL, NULL, NULL, NULL) ON CONFLICT DO UPDATE SET  ur_ingest_resource_path_match_rule_id = COALESCE(EXCLUDED.ur_ingest_resource_path_match_rule_id, ur_ingest_resource_path_match_rule_id), namespace = COALESCE(EXCLUDED.namespace, namespace), regex = COALESCE(EXCLUDED.regex, regex), flags = COALESCE(EXCLUDED.flags, flags), description = COALESCE(EXCLUDED.description, description), "updated_at" = CURRENT_TIMESTAMP, "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = ''current_user'');

INSERT INTO "ur_ingest_resource_path_match_rule" ("ur_ingest_resource_path_match_rule_id", "namespace", "regex", "flags", "nature", "priority", "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log") VALUES (''surveilr-[NATURE] style capturable executable'', ''default'', ''surveilr\[(?P<nature>[^\]]*)\]'', ''CAPTURABLE_EXECUTABLE'', ''?P<nature>'', NULL, ''Any entry with `surveilr-[XYZ]` in the path will be treated as a capturable executable extracting `XYZ` as the nature'', NULL, (CURRENT_TIMESTAMP), NULL, NULL, NULL, NULL, NULL, NULL) ON CONFLICT DO UPDATE SET  ur_ingest_resource_path_match_rule_id = COALESCE(EXCLUDED.ur_ingest_resource_path_match_rule_id, ur_ingest_resource_path_match_rule_id), namespace = COALESCE(EXCLUDED.namespace, namespace), regex = COALESCE(EXCLUDED.regex, regex), flags = COALESCE(EXCLUDED.flags, flags), description = COALESCE(EXCLUDED.description, description), "updated_at" = CURRENT_TIMESTAMP, "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = ''current_user'');

INSERT INTO "ur_ingest_resource_path_match_rule" ("ur_ingest_resource_path_match_rule_id", "namespace", "regex", "flags", "nature", "priority", "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log") VALUES (''surveilr-SQL capturable executable'', ''default'', ''surveilr-SQL'', ''CAPTURABLE_EXECUTABLE | CAPTURABLE_SQL'', NULL, NULL, ''Any entry with surveilr-SQL in the path will be treated as a capturable SQL executable and allow execution of the SQL'', NULL, (CURRENT_TIMESTAMP), NULL, NULL, NULL, NULL, NULL, NULL) ON CONFLICT DO UPDATE SET  ur_ingest_resource_path_match_rule_id = COALESCE(EXCLUDED.ur_ingest_resource_path_match_rule_id, ur_ingest_resource_path_match_rule_id), namespace = COALESCE(EXCLUDED.namespace, namespace), regex = COALESCE(EXCLUDED.regex, regex), flags = COALESCE(EXCLUDED.flags, flags), description = COALESCE(EXCLUDED.description, description), "updated_at" = CURRENT_TIMESTAMP, "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = ''current_user'');

INSERT INTO "ur_ingest_resource_path_match_rule" ("ur_ingest_resource_path_match_rule_id", "namespace", "regex", "flags", "nature", "priority", "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log") VALUES (''pdf-docx-transform-metadata'', ''default'', ''(?i)\.(?P<nature>pdf|docx)$'', ''CONTENT_ACQUIRABLE | CONTENT_ACQUIRABLE_TRANSFORM_MARKITDOWN | CONTENT_ACQUIRABLE_METADATA'', ''?P<nature>'', ''1'', ''PDF and DOCX documents with full transformation and metadata extraction'', NULL, (CURRENT_TIMESTAMP), NULL, NULL, NULL, NULL, NULL, NULL) ON CONFLICT DO UPDATE SET  ur_ingest_resource_path_match_rule_id = COALESCE(EXCLUDED.ur_ingest_resource_path_match_rule_id, ur_ingest_resource_path_match_rule_id), namespace = COALESCE(EXCLUDED.namespace, namespace), regex = COALESCE(EXCLUDED.regex, regex), flags = COALESCE(EXCLUDED.flags, flags), description = COALESCE(EXCLUDED.description, description), "updated_at" = CURRENT_TIMESTAMP, "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = ''current_user'');

INSERT INTO "ur_ingest_resource_path_match_rule" ("ur_ingest_resource_path_match_rule_id", "namespace", "regex", "flags", "nature", "priority", "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log") VALUES (''images-metadata'', ''default'', ''(?i)\.(?P<nature>jpg|jpeg|png|gif|bmp|tiff|svg|webp)$'', ''CONTENT_ACQUIRABLE | CONTENT_ACQUIRABLE_METADATA'', ''?P<nature>'', ''2'', ''Images with metadata extraction'', NULL, (CURRENT_TIMESTAMP), NULL, NULL, NULL, NULL, NULL, NULL) ON CONFLICT DO UPDATE SET  ur_ingest_resource_path_match_rule_id = COALESCE(EXCLUDED.ur_ingest_resource_path_match_rule_id, ur_ingest_resource_path_match_rule_id), namespace = COALESCE(EXCLUDED.namespace, namespace), regex = COALESCE(EXCLUDED.regex, regex), flags = COALESCE(EXCLUDED.flags, flags), description = COALESCE(EXCLUDED.description, description), "updated_at" = CURRENT_TIMESTAMP, "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = ''current_user'');

INSERT INTO "ur_ingest_resource_path_match_rule" ("ur_ingest_resource_path_match_rule_id", "namespace", "regex", "flags", "nature", "priority", "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log") VALUES (''media-metadata'', ''default'', ''(?i)\.(?P<nature>mp4|mp3)$'', ''CONTENT_ACQUIRABLE | CONTENT_ACQUIRABLE_METADATA'', ''?P<nature>'', ''3'', ''Media files with metadata extraction'', NULL, (CURRENT_TIMESTAMP), NULL, NULL, NULL, NULL, NULL, NULL) ON CONFLICT DO UPDATE SET  ur_ingest_resource_path_match_rule_id = COALESCE(EXCLUDED.ur_ingest_resource_path_match_rule_id, ur_ingest_resource_path_match_rule_id), namespace = COALESCE(EXCLUDED.namespace, namespace), regex = COALESCE(EXCLUDED.regex, regex), flags = COALESCE(EXCLUDED.flags, flags), description = COALESCE(EXCLUDED.description, description), "updated_at" = CURRENT_TIMESTAMP, "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = ''current_user'');

INSERT INTO "ur_ingest_resource_path_match_rule" ("ur_ingest_resource_path_match_rule_id", "namespace", "regex", "flags", "nature", "priority", "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log") VALUES (''jsonl-content-replace'', ''default'', ''(?i)(\.jsonl$|\.surveilr\[(?P<service>singer|meltano|airbyte|jsonl)\]\.)'', ''CONTENT_ACQUIRABLE | CONTENT_REPLACE_JSON_LINES'', NULL, ''4'', ''JSONL files and service-specific emitters for line-by-line JSON ingestion'', NULL, (CURRENT_TIMESTAMP), NULL, NULL, NULL, NULL, NULL, NULL) ON CONFLICT DO UPDATE SET  ur_ingest_resource_path_match_rule_id = COALESCE(EXCLUDED.ur_ingest_resource_path_match_rule_id, ur_ingest_resource_path_match_rule_id), namespace = COALESCE(EXCLUDED.namespace, namespace), regex = COALESCE(EXCLUDED.regex, regex), flags = COALESCE(EXCLUDED.flags, flags), description = COALESCE(EXCLUDED.description, description), "updated_at" = CURRENT_TIMESTAMP, "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = ''current_user'');

INSERT INTO "ur_ingest_resource_path_match_rule" ("ur_ingest_resource_path_match_rule_id", "namespace", "regex", "flags", "nature", "priority", "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log") VALUES (''archive-files-basic'', ''default'', ''(?i)\.(?P<nature>zip)$'', ''CONTENT_ACQUIRABLE | CONTENT_ACQUIRABLE_METADATA'', ''?P<nature>'', NULL, ''Archive files with metadata extraction'', NULL, (CURRENT_TIMESTAMP), NULL, NULL, NULL, NULL, NULL, NULL) ON CONFLICT DO UPDATE SET  ur_ingest_resource_path_match_rule_id = COALESCE(EXCLUDED.ur_ingest_resource_path_match_rule_id, ur_ingest_resource_path_match_rule_id), namespace = COALESCE(EXCLUDED.namespace, namespace), regex = COALESCE(EXCLUDED.regex, regex), flags = COALESCE(EXCLUDED.flags, flags), description = COALESCE(EXCLUDED.description, description), "updated_at" = CURRENT_TIMESTAMP, "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = ''current_user'');

;

INSERT INTO "ur_ingest_resource_path_rewrite_rule" (
          "ur_ingest_resource_path_rewrite_rule_id", "namespace", "regex", "replace", "priority", 
          "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", 
          "deleted_at", "deleted_by", "activity_log"
        ) VALUES (
          ''.plantuml -> .puml'', ''default'', ''(\\.plantuml)$'', ''.puml'', NULL, ''Treat .plantuml as .puml files'',
          NULL, CURRENT_TIMESTAMP, ''SYSTEM'', NULL, NULL, NULL, NULL, NULL
        ) ON CONFLICT(ur_ingest_resource_path_rewrite_rule_id) DO NOTHING;

INSERT INTO "ur_ingest_resource_path_rewrite_rule" (
          "ur_ingest_resource_path_rewrite_rule_id", "namespace", "regex", "replace", "priority", 
          "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", 
          "deleted_at", "deleted_by", "activity_log"
        ) VALUES (
          ''.text -> .txt'', ''default'', ''(\\.text)$'', ''.txt'', NULL, ''Treat .text as .txt files'',
          NULL, CURRENT_TIMESTAMP, ''SYSTEM'', NULL, NULL, NULL, NULL, NULL
        ) ON CONFLICT(ur_ingest_resource_path_rewrite_rule_id) DO NOTHING;

INSERT INTO "ur_ingest_resource_path_rewrite_rule" (
          "ur_ingest_resource_path_rewrite_rule_id", "namespace", "regex", "replace", "priority", 
          "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", 
          "deleted_at", "deleted_by", "activity_log"
        ) VALUES (
          ''.yaml -> .yml'', ''default'', ''(\\.yaml)$'', ''.yml'', NULL, ''Treat .yaml as .yml files'',
          NULL, CURRENT_TIMESTAMP, ''SYSTEM'', NULL, NULL, NULL, NULL, NULL
        ) ON CONFLICT(ur_ingest_resource_path_rewrite_rule_id) DO NOTHING;

INSERT INTO "ur_ingest_resource_path_rewrite_rule" (
          "ur_ingest_resource_path_rewrite_rule_id", "namespace", "regex", "replace", "priority", 
          "description", "elaboration", "created_at", "created_by", "updated_at", "updated_by", 
          "deleted_at", "deleted_by", "activity_log"
        ) VALUES (
          ''.ndjson -> .jsonl'', ''default'', ''(\\.ndjson)$'', ''.jsonl'', NULL, ''Treat .ndjson as .jsonl files'',
          NULL, CURRENT_TIMESTAMP, ''SYSTEM'', NULL, NULL, NULL, NULL, NULL
        ) ON CONFLICT(ur_ingest_resource_path_rewrite_rule_id) DO NOTHING;

;

INSERT INTO "party_type" (
          "party_type_id", "code", "value", "created_at", "created_by", "updated_at", "updated_by", 
          "deleted_at", "deleted_by", "activity_log"
        ) VALUES (
          ''01'' || upper(substr(hex(randomblob(10)), 1, 25)), ''ORGANIZATION'', ''Organization'', 
          NULL, NULL, NULL, NULL, NULL, NULL, NULL
        ) ON CONFLICT DO NOTHING;

INSERT INTO "party_type" (
          "party_type_id", "code", "value", "created_at", "created_by", "updated_at", "updated_by", 
          "deleted_at", "deleted_by", "activity_log"
        ) VALUES (
          ''01'' || upper(substr(hex(randomblob(10)), 1, 25)), ''PERSON'', ''Person'', 
          NULL, NULL, NULL, NULL, NULL, NULL, NULL
        ) ON CONFLICT DO NOTHING;

;

INSERT INTO "orchestration_nature" (
          "orchestration_nature_id", "nature", "elaboration", "created_at", "created_by", 
          "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log"
        ) VALUES (
          ''surveilr-transform-csv'', ''Transform CSV'', NULL, CURRENT_TIMESTAMP, ''SYSTEM'', 
          NULL, NULL, NULL, NULL, NULL
        ) ON CONFLICT(orchestration_nature_id) DO NOTHING;

INSERT INTO "orchestration_nature" (
          "orchestration_nature_id", "nature", "elaboration", "created_at", "created_by", 
          "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log"
        ) VALUES (
          ''surveilr-transform-xml'', ''Transform XML'', NULL, CURRENT_TIMESTAMP, ''SYSTEM'', 
          NULL, NULL, NULL, NULL, NULL
        ) ON CONFLICT(orchestration_nature_id) DO NOTHING;

INSERT INTO "orchestration_nature" (
          "orchestration_nature_id", "nature", "elaboration", "created_at", "created_by", 
          "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log"
        ) VALUES (
          ''surveilr-transform-html'', ''Transform HTML'', NULL, CURRENT_TIMESTAMP, ''SYSTEM'', 
          NULL, NULL, NULL, NULL, NULL
        ) ON CONFLICT(orchestration_nature_id) DO NOTHING;

;

INSERT INTO "uniform_resource_graph" ("name", "elaboration") VALUES (''filesystem'', ''{}'') ON CONFLICT(name) DO NOTHING;

INSERT INTO "uniform_resource_graph" ("name", "elaboration") VALUES (''imap'', ''{}'') ON CONFLICT(name) DO NOTHING;

INSERT INTO "uniform_resource_graph" ("name", "elaboration") VALUES (''osquery-ms'', ''{}'') ON CONFLICT(name) DO NOTHING;

INSERT INTO "uniform_resource_graph" ("name", "elaboration") VALUES (''snmp'', ''{}'') ON CONFLICT(name) DO NOTHING;', '4c99494ebf9c1cc386ea6d8c7e128a2af4fe51dd', 'Seed data which provides default configuration for surveilr app',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GRB9RHJP8CAS', 'AI LLM Prompt', 'rssd-init', 'understand notebooks schema',
      NULL, 'Understand the following structure of an SQLite database designed to store code notebooks and execution kernels.
The database comprises three main tables: ''code_notebook_kernel'', ''code_notebook_cell'', and ''code_notebook_state''.

1. ''code_notebook_kernel'': Stores different types of execution kernels (SQL, Documentation, AI LLM Prompt, etc.)

2. ''code_notebook_cell'': Stores the actual code cells with their interpretable code and metadata

3. ''code_notebook_state'': Tracks changes in the state of each cell for migration and execution tracking

The relationships are as follows:
- Each cell in ''code_notebook_cell'' is associated with a kernel in ''code_notebook_kernel''.
- The ''code_notebook_state'' table tracks changes in the state of each cell, linking back to the ''code_notebook_cell'' table.

This system allows for versioned, trackable, and executable code notebooks with full provenance tracking.', '631587d4dfdd618b7e04322b4fc2ad9c9ac57542', 'Prepares a prompt that will allow the user to teach an LLM about this project''s code notebooks schema',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GRR1X77SKSIF', 'AI LLM Prompt', 'rssd-init', 'understand service schema',
      NULL, 'TODO: add table and column descriptions into migratableSQL to help LLMs understand the service schema and generate appropriate SQL queries.', '5eaed05dc6f3e964ddba13eb08dcc05f8be66754', 'Prepares a prompt that will allow the user to teach an LLM about this project''s service schema',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GRO3NSJ3W939', 'SQL', 'osQuery Management Server (Prime)', 'System Information',
      '{"osquery-ms-interval":60,"results-uniform-resource-store-jq-filters":["del(.calendarTime, .unixTime, .action, .counter)"],"results-uniform-resource-captured-jq-filters":["{calendarTime, unixTime}"],"targets":["darwin","windows","linux"],"singleton":false}', 'SELECT * FROM system_info', '16cc9b141b5e3a1b60906bd4cb62ac9398960134', 'System information for identification.',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GRHXWUKBTRB5', 'SQL', 'osQuery Management Server (Prime)', 'osquery-ms Boundary (Linux and Macos)',
      '{"osquery-ms-interval":60,"results-uniform-resource-store-jq-filters":["del(.calendarTime, .unixTime, .action, .counter)"],"results-uniform-resource-captured-jq-filters":["{calendarTime, unixTime}"],"targets":["linux","darwin"],"singleton":true}', 'SELECT DISTINCT value, key FROM process_envs WHERE key=''SURVEILR_OSQUERY_BOUNDARY'';', '60b8b75382b3f448b8d7b12e74ed4dd598dde45e', 'Get the boundary for a node.',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GREUL6DCKL8M', 'SQL', 'osQuery Management Server (Prime)', 'osquery-ms Boundary (Windows)',
      '{"osquery-ms-interval":60,"results-uniform-resource-store-jq-filters":["del(.calendarTime, .unixTime, .action, .counter)"],"results-uniform-resource-captured-jq-filters":["{calendarTime, unixTime}"],"targets":["windows"],"singleton":true}', 'SELECT DISTINCT value, variable FROM default_environment WHERE variable=''SURVEILR_OSQUERY_BOUNDARY'';', 'c00e47a212d24e153372d5e232d0044502deeee3', 'Get the boundary for a node.',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GROY107C19FK', 'SQL', 'osQuery Management Server (Prime)', 'Installed Macos software',
      '{"osquery-ms-interval":60,"results-uniform-resource-store-jq-filters":["del(.calendarTime, .unixTime, .action, .counter)"],"results-uniform-resource-captured-jq-filters":["{calendarTime, unixTime}"],"targets":["darwin"],"singleton":false}', 'SELECT name AS name, bundle_short_version AS version, '' AS source FROM homebrew_packages;', '7d6e973d51c710421c03d5e90d02cbfecb4a5047', 'Get all software installed on a Macos computer, including browser plugins and installed packages. Note that this does not include other running processes in the processes table.',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GRBZZJRBPP03', 'SQL', 'osQuery Management Server (Prime)', 'Installed Windows software',
      '{"osquery-ms-interval":60,"results-uniform-resource-store-jq-filters":["del(.calendarTime, .unixTime, .action, .counter)"],"results-uniform-resource-captured-jq-filters":["{calendarTime, unixTime}"],"targets":["windows"],"singleton":false}', 'SELECT name AS name, version AS version, '' AS source FROM chocolatey_packages;', 'f248d4270e5cdda0a641d8111dd38e4e09f26d8e', 'Get all software installed on a Windows computer, including browser plugins and installed packages. Note that this does not include other running processes in the processes table.',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GRNJ37O0I9LA', 'SQL', 'osQuery Management Server (Prime)', 'Installed Linux software',
      '{"osquery-ms-interval":60,"results-uniform-resource-store-jq-filters":["del(.calendarTime, .unixTime, .action, .counter)"],"results-uniform-resource-captured-jq-filters":["{calendarTime, unixTime}"],"targets":["linux"],"singleton":false}', 'SELECT name AS name, version AS version, '' AS source FROM python_packages;', 'b650542e7386bc1c4f5665b3c3ecf89d698e0403', 'Get all software installed on a Linux computer, including browser plugins and installed packages. Note that this does not include other running processes in the processes table.',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GRX9IOVDOJ55', 'SQL', 'osQuery Management Server (Prime)', 'Network Interfaces (Linux and Macos)',
      '{"osquery-ms-interval":60,"results-uniform-resource-store-jq-filters":["del(.calendarTime, .unixTime, .action, .counter)"],"results-uniform-resource-captured-jq-filters":["{calendarTime, unixTime}"],"targets":["linux","darwin"],"singleton":false}', '
      SELECT
          ia.address,
          id.mac
      FROM
          interface_addresses ia
          JOIN interface_details id ON id.interface = ia.interface
          JOIN routes r ON r.interface = ia.interface
      WHERE
          (r.destination = ''0.0.0.0'' OR r.destination = ''::'') AND r.netmask = 0
          AND r.type = ''gateway''
          AND (
          inet_aton(ia.address) IS NOT NULL AND (
            split(ia.address, ''.'', 0) = ''10''
            OR (split(ia.address, ''.'', 0) = ''172'' AND (CAST(split(ia.address, ''.'', 1) AS INTEGER) & 0xf0) = 16)
            OR (split(ia.address, ''.'', 0) = ''192'' AND split(ia.address, ''.'', 1) = ''168'')
          )
          OR (inet_aton(ia.address) IS NULL AND regex_match(lower(ia.address), ''^f[cd][0-9a-f][0-9a-f]:[0-9a-f:]+'', 0) IS NOT NULL)
        )
      ORDER BY
          r.metric ASC,
        inet_aton(ia.address) IS NOT NULL DESC
      LIMIT 1;
    ', '1cd5770b43255896ffe106b12cd34bb4ebcc2f94', 'Retrieves information about network interfaces on macOS and Linux devices.',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GROW868IH11H', 'SQL', 'osQuery Management Server (Prime)', 'Network Interfaces (Windows)',
      '{"osquery-ms-interval":60,"results-uniform-resource-store-jq-filters":["del(.calendarTime, .unixTime, .action, .counter)"],"results-uniform-resource-captured-jq-filters":["{calendarTime, unixTime}"],"targets":["windows"],"singleton":false}', '
      SELECT
          ia.address,
          id.mac
      FROM
          interface_addresses ia
          JOIN interface_details id ON id.interface = ia.interface
          JOIN routes r ON r.interface = ia.address
      WHERE
          (r.destination = ''0.0.0.0'' OR r.destination = ''::'') AND r.netmask = 0
          AND r.type = ''remote''
          AND (
          inet_aton(ia.address) IS NOT NULL AND (
            split(ia.address, ''.'', 0) = ''10''
            OR (split(ia.address, ''.'', 0) = ''172'' AND (CAST(split(ia.address, ''.'', 1) AS INTEGER) & 0xf0) = 16)
            OR (split(ia.address, ''.'', 0) = ''192'' AND split(ia.address, ''.'', 1) = ''168'')
          )
          OR (inet_aton(ia.address) IS NULL AND regex_match(lower(ia.address), ''^f[cd][0-9a-f][0-9a-f]:[0-9a-f:]+'', 0) IS NOT NULL)
        )
      ORDER BY
          r.metric ASC,
        inet_aton(ia.address) IS NOT NULL DESC
      LIMIT 1;
    ', '52ec98e0821879a6a0a682198fdfa58944883117', 'Retrieves information about network interfaces on devices running windows.',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GR084G59RFR0', 'SQL', 'osQuery Management Server (Prime)', 'OS Version (Linux and Macos)',
      '{"osquery-ms-interval":60,"results-uniform-resource-store-jq-filters":["del(.calendarTime, .unixTime, .action, .counter)"],"results-uniform-resource-captured-jq-filters":["{calendarTime, unixTime}"],"targets":["linux","darwin"],"singleton":false}', 'SELECT
    os.name,
    os.major,
    os.minor,
    os.patch,
    os.extra,
    os.build,
    os.arch,
    os.platform,
    os.version AS version,
    k.version AS kernel_version
  FROM
    os_version os,
    kernel_info k;
', '6e0cb5aa60ef1b85e152db0d0d8ab291e6b26fef', 'A single row containing the operating system name and version.',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GSJDP4AF089B', 'SQL', 'osQuery Management Server (Prime)', 'OS Version (Windows)',
      '{"osquery-ms-interval":60,"results-uniform-resource-store-jq-filters":["del(.calendarTime, .unixTime, .action, .counter)"],"results-uniform-resource-captured-jq-filters":["{calendarTime, unixTime}"],"targets":["windows"],"singleton":false}', '
    WITH display_version_table AS (
      SELECT data as display_version
      FROM registry
      WHERE path = ''HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows NT\CurrentVersion\DisplayVersion''
    ),
    ubr_table AS (
      SELECT data AS ubr
      FROM registry
      WHERE path =''HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows NT\CurrentVersion\UBR''
    )
    SELECT
      os.name,
      COALESCE(d.display_version, '''') AS display_version,
      COALESCE(CONCAT((SELECT version FROM os_version), ''.'', u.ubr), k.version) AS version
    FROM
      os_version os,
      kernel_info k
    LEFT JOIN
      display_version_table d
    LEFT JOIN
      ubr_table u;
', 'f4e22e551b3b8a052e4d09bfe4dc9b326475cfa7', 'A single row containing the operating system name and version.',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GSZMXOZU297', 'SQL', 'osQuery Management Server (Prime)', 'Available Disk Space (Linux and Macos)',
      '{"osquery-ms-interval":60,"results-uniform-resource-store-jq-filters":["del(.calendarTime, .unixTime, .action, .counter)"],"results-uniform-resource-captured-jq-filters":["{calendarTime, unixTime}"],"targets":["linux","darwin"],"singleton":true}', '
    SELECT
      (blocks_available * 100 / blocks) AS percent_disk_space_available,
      round((blocks_available * blocks_size * 10e-10),2) AS gigs_disk_space_available,
      round((blocks           * blocks_size * 10e-10),2) AS gigs_total_disk_space
    FROM mounts
    WHERE path = ''/'' LIMIT 1;
', '2b5a8e3ea725a39ed1cbe191c55e3910756934a5', 'Retrieves total amount of free disk space on a host.',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GSYVWKP9ES2R', 'SQL', 'osQuery Management Server (Prime)', 'Available Disk Space (Windows)',
      '{"osquery-ms-interval":60,"results-uniform-resource-store-jq-filters":["del(.calendarTime, .unixTime, .action, .counter)"],"results-uniform-resource-captured-jq-filters":["{calendarTime, unixTime}"],"targets":["windows"],"singleton":true}', '
    SELECT
      ROUND((sum(free_space) * 100 * 10e-10) / (sum(size) * 10e-10)) AS percent_disk_space_available,
      ROUND(sum(free_space) * 10e-10) AS gigs_disk_space_available,
      ROUND(sum(size)       * 10e-10) AS gigs_total_disk_space
    FROM logical_drives
    WHERE file_system = ''NTFS'' LIMIT 1;
', '036aa64aaa0b78a846ae3914f9627833493a4de0', 'Retrieves total amount of free disk space on a Windows host.',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GSM4HRZ5JDRF', 'SQL', 'osQuery Management Server (Prime)', 'Users',
      '{"osquery-ms-interval":60,"results-uniform-resource-store-jq-filters":["del(.calendarTime, .unixTime, .action, .counter)"],"results-uniform-resource-captured-jq-filters":["{calendarTime, unixTime}"],"targets":["darwin","windows","linux"],"singleton":false}', 'SELECT * FROM users', 'e9e19fac540eec4a59c5f12011f012b46295cbd7', 'Get users for security monitoring.',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GSFLD0YU3699', 'SQL', 'osQuery Management Server (Prime)', 'Listening Ports',
      '{"osquery-ms-interval":60,"results-uniform-resource-store-jq-filters":["del(.calendarTime, .unixTime, .action, .counter)"],"results-uniform-resource-captured-jq-filters":["{calendarTime, unixTime}"],"targets":["darwin","windows","linux"],"singleton":false}', 'SELECT p.name, p.path FROM listening_ports l JOIN processes p USING (pid);', 'e8bf48851505286fbe16ae3e60e090fa76d44e9a', 'Get listening ports for security monitoring.',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name",
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description",
      "arguments", "created_at", "created_by", "updated_at", "updated_by",
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GSBA5HT95A5A', 'SQL', 'osQuery Management Server (Prime)', 'Server Uptime',
      '{"osquery-ms-interval":60,"results-uniform-resource-store-jq-filters":["del(.calendarTime, .unixTime, .action, .counter)"],"results-uniform-resource-captured-jq-filters":["{calendarTime, unixTime}"],"targets":["linux","darwin","windows"],"singleton":true}', 'SELECT * FROM uptime LIMIT 1;', '5deb02948d93120fa7fc1493ebfcc1d8cb058cac', 'Get server uptime for monitoring.',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name",
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description",
      "arguments", "created_at", "created_by", "updated_at", "updated_by",
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GSDCKR7XMNP2', 'SQL', 'osQuery Management Server (Prime)', 'Docker Containers',
      '{"osquery-ms-interval":60,"results-uniform-resource-store-jq-filters":["del(.calendarTime, .unixTime, .action, .counter)"],"results-uniform-resource-captured-jq-filters":["{calendarTime, unixTime}"],"targets":["linux","darwin"],"singleton":false}', 'SELECT
  c.name,
  c.image,
  datetime(i.created, ''unixepoch'') AS image_created,
  i.size_bytes,
  c.status,
  datetime(c.created, ''unixepoch'') AS container_created,
  c.started_at,
  c.finished_at,
  s.cpu_total_usage,
  s.memory_usage,
  s.memory_limit,
  s.network_rx_bytes,
  s.network_tx_bytes,
  GROUP_CONCAT(DISTINCT p.host_port || ''->'' || p.port) AS ports
FROM docker_containers c
LEFT JOIN docker_images i ON c.image_id = i.id
LEFT JOIN docker_container_stats s ON c.id = s.id
LEFT JOIN docker_container_networks n ON c.id = n.id
LEFT JOIN docker_container_ports p ON c.id = p.id
LEFT JOIN docker_container_mounts m ON c.id = m.id
GROUP BY c.id;', '5b5e161d121eeae155da826bae709a392ff8bf6a', 'Get comprehensive Docker container information including images, stats, networks, ports, and mounts. Consolidates listContainers, dockerImage, containerNetworkInformation, and dockerNetwork queries to reduce database size.',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GS76UZE7RAZG', 'SQL', 'osQuery Management Server (Policy)', 'Full disk encryption enabled (Linux)',
      '{"osquery-ms-interval":60,"results-uniform-resource-store-jq-filters":["del(.calendarTime, .unixTime, .action, .counter)"],"results-uniform-resource-captured-jq-filters":["{calendarTime, unixTime}"],"targets":["linux"],"singleton":false,"policy":{"required_note":"Checks if the root drive is encrypted. There are many ways to encrypt Linux systems. This is the default on distributions such as Ubuntu.","resolution":"Ensure the image deployed to your Linux workstation includes full disk encryption.","critical":false}}', 'SELECT
  CASE
    WHEN EXISTS (
      SELECT 1
      FROM mounts m
      JOIN disk_encryption d ON m.device_alias = d.name
      WHERE d.encrypted = 1 AND m.path = ''/''
    ) THEN ''true''
    ELSE ''false''
  END AS policy_result;
', '5ed53ba8be27d69b071b3d26f839c478b569ee10', 'Checks if the root drive is encrypted.',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GSWF6W7YVZGH', 'SQL', 'osQuery Management Server (Policy)', 'Full disk encryption enabled (Macos)',
      '{"osquery-ms-interval":60,"results-uniform-resource-store-jq-filters":["del(.calendarTime, .unixTime, .action, .counter)"],"results-uniform-resource-captured-jq-filters":["{calendarTime, unixTime}"],"targets":["darwin"],"singleton":false,"policy":{"required_note":"Checks to make sure that full disk encryption (FileVault) is enabled on macOS devices.","resolution":"To enable full disk encryption, on the failing device, select System Preferences > Security & Privacy > FileVault > Turn On FileVault.","critical":false}}', 'SELECT
  CASE
    WHEN EXISTS (
      SELECT 1
      FROM disk_encryption
      WHERE user_uuid IS NOT '''' AND filevault_status = ''on''
    ) THEN ''true''
    ELSE ''false''
  END AS policy_result;
', '858f800d3e08eda51d7b75f8d5b3f0c0b5c9a1d9', 'Checks if the root drive is encrypted.',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GSWIRIKUQ81Z', 'SQL', 'osQuery Management Server (Policy)', 'Full disk encryption enabled (Windows)',
      '{"osquery-ms-interval":60,"results-uniform-resource-store-jq-filters":["del(.calendarTime, .unixTime, .action, .counter)"],"results-uniform-resource-captured-jq-filters":["{calendarTime, unixTime}"],"targets":["windows"],"singleton":false,"policy":{"required_note":"Checks to make sure that full disk encryption is enabled on Windows devices.","resolution":"To get additional information, run the following osquery query on the failing device: SELECT * FROM bitlocker_info. In the query results, if protection_status is 2, then the status cannot be determined. If it is 0, it is considered unprotected. Use the additional results (percent_encrypted, conversion_status, etc.) to help narrow down the specific reason why Windows considers the volume unprotected.","critical":false}}', 'SELECT
  CASE
    WHEN EXISTS (
      SELECT 1
      FROM bitlocker_info
      WHERE drive_letter = ''C:'' AND protection_status = 1
    ) THEN ''true''
    ELSE ''false''
  END AS policy_result;
', '72cd8802ce981e6577e12fff7b0b27b82e868322', 'Checks if the root drive is encrypted.',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GSAHKVZ89V8S', 'SQL', 'osQuery Management Server (Policy)', 'SSH keys encrypted',
      '{"osquery-ms-interval":60,"results-uniform-resource-store-jq-filters":["del(.calendarTime, .unixTime, .action, .counter)"],"results-uniform-resource-captured-jq-filters":["{calendarTime, unixTime}"],"targets":["darwin","windows","linux"],"singleton":false,"policy":{"required_note":"osQuery must have Full Disk Access.","resolution":"Use this command to encrypt existing SSH keys by providing the path to the file: ssh-keygen -o -p -f /path/to/file","critical":false}}', 'SELECT
  CASE
    WHEN NOT EXISTS (
      SELECT 1
      FROM users
      CROSS JOIN user_ssh_keys USING (uid)
      WHERE encrypted = ''0''
    ) THEN ''true''
    ELSE ''false''
  END AS policy_result;
', '29269559512160a40089a61a32aa745ae8315dc8', 'Policy passes if all keys are encrypted, including if no keys are present.',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GSNAF0Y0PN17', 'Text Asset (.puml)', 'rssd-init', 'surveilr-code-notebooks-erd.auto.puml',
      NULL, '@startuml surveilr-code-notebooks-erd
!define TABLE(name,desc) class name as "desc" << (T,#FFAAAA) >>
!define ENUM(name,desc) enum name as "desc" << (E,#FFFFAA) >>

TABLE(code_notebook_kernel, "Code Notebook Kernel")
TABLE(code_notebook_cell, "Code Notebook Cell") 
TABLE(code_notebook_state, "Code Notebook State")

code_notebook_kernel ||--o{ code_notebook_cell : kernel_id
code_notebook_cell ||--o{ code_notebook_state : cell_id

@enduml', 'e234f1fcc38250c46bc48eccc74cf9dda3c6813c', 'ERD diagram for surveilr code notebooks',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GSODQJNYKCBG', 'Text Asset (.puml)', 'rssd-init', 'surveilr-service-erd.auto.puml',
      NULL, '@startuml surveilr-service-erd
!define TABLE(name,desc) class name as "desc" << (T,#FFAAAA) >>

TABLE(device, "Device")
TABLE(party, "Party")
TABLE(organization, "Organization")

@enduml', '7fe53c06552bb90647a06283fb8d74e6e7ba7cf2', 'ERD diagram for surveilr service schema',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GSZHN9RH2VAN', 'Text Asset (.rs)', 'rssd-init', 'models_polygenix.rs',
      NULL, '// Rust models for surveilr polygenix integration
// TODO: Generate actual Rust models from Drizzle schema

pub struct Device {
    pub device_id: String,
    pub device_name: String,
}

pub struct Party {
    pub party_id: String, 
    pub party_name: String,
}', 'bbcc883775f44d1064375104a4debfc88c2f0d34', 'Rust models for polygenix integration',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

INSERT INTO "code_notebook_cell" (
      "code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", 
      "cell_governance", "interpretable_code", "interpretable_code_hash", "description", 
      "arguments", "created_at", "created_by", "updated_at", "updated_by", 
      "deleted_at", "deleted_by", "activity_log"
    ) VALUES (
      '01MLBB42GS2PKQ2X2IV7', 'SQL', 'ConstructionSqlNotebook', 'auto_generate_console_content_tabular_sqlpage_files',
      NULL, '-- Auto-generate console content for all tables and views
-- This recreates the original auto-generation system using Drizzle

-- Delete existing auto-generated files
DELETE FROM sqlpage_files WHERE path like ''console/content/table/%.auto.sql'';
DELETE FROM sqlpage_files WHERE path like ''console/content/view/%.auto.sql'';

-- Generate table browser pages for every table
INSERT OR REPLACE INTO sqlpage_files (path, contents)
  SELECT
      ''console/content/table/'' || name || ''.auto.sql'',
      ''SELECT '' || quote(''dynamic'') || '' AS component, sqlpage.run_sql('' || quote(''shell/shell.sql'') || '') AS properties;

        SELECT '' || quote(''breadcrumb'') || '' AS component;
        SELECT ''''Home'''' as title,sqlpage.environment_variable(''''SQLPAGE_SITE_PREFIX'''') || ''''/'''' AS link;
        SELECT ''''Console'''' as title,sqlpage.environment_variable(''''SQLPAGE_SITE_PREFIX'''') || ''''/console'''' AS link;
        SELECT ''''Content'''' as title,sqlpage.environment_variable(''''SQLPAGE_SITE_PREFIX'''') || ''''/console/content'''' AS link;
        SELECT '''''' || name  || '' table'''' as title, ''''#'''' AS link;

        SELECT '' || quote(''title'') || '' AS component, '''''' || name || '' (table) Content'''' as contents;

        SET total_rows = (SELECT COUNT(*) FROM '' || name || '');
        SET limit = COALESCE($limit, 50);
        SET offset = COALESCE($offset, 0);
        SET total_pages = ($total_rows + $limit - 1) / $limit;
        SET current_page = ($offset / $limit) + 1;

        SELECT ''''text'''' AS component, ''''['' || name || '' (table) Schema](console/info-schema/table.sql?name='' || name || ''&stats=yes)'''' AS contents_md;
        
        SELECT ''''text'''' AS component,
          ''''- Start Row: '''' || $offset || ''''
'''' ||
          ''''- Rows per Page: '''' || $limit || ''''
'''' ||
          ''''- Total Rows: '''' || $total_rows || ''''
'''' ||
          ''''- Current Page: '''' || $current_page || ''''
'''' ||
          ''''- Total Pages: '''' || $total_pages as contents_md
        WHERE $stats IS NOT NULL;

        -- Display table with pagination
        SELECT '' || quote(''table'') || '' AS component,
              TRUE AS sort,
              TRUE AS search,
              TRUE AS hover,
              TRUE AS striped_rows,
              TRUE AS small;
              
        SELECT * FROM '' || name || ''
        LIMIT $limit
        OFFSET $offset;

      SELECT ''''text'''' AS component,
          (SELECT CASE WHEN $current_page > 1 THEN ''''[Previous](?limit='''' || $limit || ''''&offset='''' || ($offset - $limit) || '''')'''' ELSE '''''''' END) || '''' '''' ||
          ''''(Page '''' || $current_page || '''' of '''' || $total_pages || '''') '''' ||
          (SELECT CASE WHEN $current_page < $total_pages THEN ''''[Next](?limit='''' || $limit || ''''&offset='''' || ($offset + $limit) || '''')'''' ELSE '''''''' END)
          AS contents_md;''
  FROM sqlite_master 
  WHERE type = ''table'' 
    AND name NOT LIKE ''sqlite_%'' 
    AND name NOT IN (''sqlpage_files'', ''sqlpage_aide_navigation'');

-- Generate view browser pages for every view
INSERT OR REPLACE INTO sqlpage_files (path, contents)
  SELECT
      ''console/content/view/'' || name || ''.auto.sql'',
      ''SELECT '' || quote(''dynamic'') || '' AS component, sqlpage.run_sql('' || quote(''shell/shell.sql'') || '') AS properties;

        SELECT '' || quote(''breadcrumb'') || '' AS component;
        SELECT ''''Home'''' as title,sqlpage.environment_variable(''''SQLPAGE_SITE_PREFIX'''') || ''''/'''' AS link;
        SELECT ''''Console'''' as title,sqlpage.environment_variable(''''SQLPAGE_SITE_PREFIX'''') || ''''/console'''' AS link;
        SELECT ''''Content'''' as title,sqlpage.environment_variable(''''SQLPAGE_SITE_PREFIX'''') || ''''/console/content'''' AS link;
        SELECT '''''' || name  || '' view'''' as title, ''''#'''' AS link;

        SELECT '' || quote(''title'') || '' AS component, '''''' || name || '' (view) Content'''' as contents;

        SET total_rows = (SELECT COUNT(*) FROM '' || name || '');
        SET limit = COALESCE($limit, 50);
        SET offset = COALESCE($offset, 0);
        SET total_pages = ($total_rows + $limit - 1) / $limit;
        SET current_page = ($offset / $limit) + 1;

        SELECT ''''text'''' AS component, ''''['' || name || '' (view) Schema](console/info-schema/view.sql?name='' || name || ''&stats=yes)'''' AS contents_md;
        
        SELECT ''''text'''' AS component,
          ''''- Start Row: '''' || $offset || ''''
'''' ||
          ''''- Rows per Page: '''' || $limit || ''''
'''' ||
          ''''- Total Rows: '''' || $total_rows || ''''
'''' ||
          ''''- Current Page: '''' || $current_page || ''''
'''' ||
          ''''- Total Pages: '''' || $total_pages as contents_md
        WHERE $stats IS NOT NULL;

        -- Display view with pagination
        SELECT '' || quote(''table'') || '' AS component,
              TRUE AS sort,
              TRUE AS search,
              TRUE AS hover,
              TRUE AS striped_rows,
              TRUE AS small;
              
        SELECT * FROM '' || name || ''
        LIMIT $limit
        OFFSET $offset;

        SELECT ''''text'''' AS component,
            (SELECT CASE WHEN $current_page > 1 THEN ''''[Previous](?limit='''' || $limit || ''''&offset='''' || ($offset - $limit) || '''')'''' ELSE '''''''' END) || '''' '''' ||
            ''''(Page '''' || $current_page || '''' of '''' || $total_pages || '''') '''' ||
            (SELECT CASE WHEN $current_page < $total_pages THEN ''''[Next](?limit='''' || $limit || ''''&offset='''' || ($offset + $limit) || '''')'''' ELSE '''''''' END)
            AS contents_md;''
  FROM sqlite_master 
  WHERE type = ''view'';

-- Generate redirect files from .sql to .auto.sql
INSERT OR IGNORE INTO sqlpage_files (path, contents)
  SELECT
      ''console/content/table/'' || name || ''.sql'',
      ''SELECT ''''redirect'''' AS component,sqlpage.environment_variable(''''SQLPAGE_SITE_PREFIX'''') || ''''/console/content/table/'' || name || ''.auto.sql'''' AS link WHERE $stats IS NULL;
      SELECT ''''redirect'''' AS component,sqlpage.environment_variable(''''SQLPAGE_SITE_PREFIX'''') || ''''/console/content/table/'' || name || ''.auto.sql?stats='''' || $stats AS link WHERE $stats IS NOT NULL;''
  FROM sqlite_master 
  WHERE type = ''table'' 
    AND name NOT LIKE ''sqlite_%'' 
    AND name NOT IN (''sqlpage_files'', ''sqlpage_aide_navigation'');

INSERT OR IGNORE INTO sqlpage_files (path, contents)
  SELECT
      ''console/content/view/'' || name || ''.sql'',
      ''SELECT ''''redirect'''' AS component,sqlpage.environment_variable(''''SQLPAGE_SITE_PREFIX'''') || ''''/console/content/view/'' || name || ''.auto.sql'''' AS link WHERE $stats IS NULL;
      SELECT ''''redirect'''' AS component,sqlpage.environment_variable(''''SQLPAGE_SITE_PREFIX'''') || ''''/console/content/view/'' || name || ''.auto.sql?stats='''' || $stats AS link WHERE $stats IS NOT NULL;''
  FROM sqlite_master 
  WHERE type = ''view'';', 'e79b80796b3c784b5c503c325c6c0f8fdc9401d0', 'A series of idempotent INSERT statements which will auto-generate "default" content for all tables and views',
      NULL, CURRENT_TIMESTAMP, (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'),
      NULL, NULL, NULL, NULL, NULL
    ) ON CONFLICT DO UPDATE SET
      interpretable_code = EXCLUDED.interpretable_code,
      interpretable_code_hash = EXCLUDED.interpretable_code_hash,
      description = COALESCE(EXCLUDED.description, description),
      cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance),
      "updated_at" = CURRENT_TIMESTAMP,
      "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');

-- Web UI content (SQLPage files and navigation) generated by Drizzle decorators
-- SQLPage files table for web UI content
CREATE TABLE IF NOT EXISTS "sqlpage_files" (
  "path" VARCHAR PRIMARY KEY NOT NULL,
  "contents" TEXT NOT NULL,
  "last_modified" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP
);

-- Navigation INSERT statements;

INSERT INTO "sqlpage_aide_navigation" (
        "namespace", "parent_path", "sibling_order", "path", "url", "caption", 
        "abbreviated_caption", "title", "description", "elaboration"
      ) VALUES (
        'prime', NULL, 1, 
        'console/index.sql', NULL, 'Console', NULL,
        NULL, 'Administrative tools and system management', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        title = EXCLUDED.title, 
        abbreviated_caption = EXCLUDED.abbreviated_caption, 
        description = EXCLUDED.description, 
        url = EXCLUDED.url, 
        sibling_order = EXCLUDED.sibling_order;
INSERT INTO "sqlpage_aide_navigation" (
        "namespace", "parent_path", "sibling_order", "path", "url", "caption", 
        "abbreviated_caption", "title", "description", "elaboration"
      ) VALUES (
        'prime', NULL, 10, 
        'console/info-schema/index.sql', NULL, 'RSSD Information Schema', 'Info Schema',
        NULL, 'Schema of database tables and views', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        title = EXCLUDED.title, 
        abbreviated_caption = EXCLUDED.abbreviated_caption, 
        description = EXCLUDED.description, 
        url = EXCLUDED.url, 
        sibling_order = EXCLUDED.sibling_order;
INSERT INTO "sqlpage_aide_navigation" (
        "namespace", "parent_path", "sibling_order", "path", "url", "caption", 
        "abbreviated_caption", "title", "description", "elaboration"
      ) VALUES (
        'prime', NULL, 20, 
        'console/sqlpage-files/index.sql', NULL, 'SQLPage Files', NULL,
        NULL, 'Web UI content management', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        title = EXCLUDED.title, 
        abbreviated_caption = EXCLUDED.abbreviated_caption, 
        description = EXCLUDED.description, 
        url = EXCLUDED.url, 
        sibling_order = EXCLUDED.sibling_order;
INSERT INTO "sqlpage_aide_navigation" (
        "namespace", "parent_path", "sibling_order", "path", "url", "caption", 
        "abbreviated_caption", "title", "description", "elaboration"
      ) VALUES (
        'prime', NULL, 25, 
        'console/sqlpage-nav/index.sql', NULL, 'SQLPage Navigation', NULL,
        NULL, 'Web UI navigation structure', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        title = EXCLUDED.title, 
        abbreviated_caption = EXCLUDED.abbreviated_caption, 
        description = EXCLUDED.description, 
        url = EXCLUDED.url, 
        sibling_order = EXCLUDED.sibling_order;
INSERT INTO "sqlpage_aide_navigation" (
        "namespace", "parent_path", "sibling_order", "path", "url", "caption", 
        "abbreviated_caption", "title", "description", "elaboration"
      ) VALUES (
        'prime', NULL, 30, 
        'console/notebooks/index.sql', NULL, 'Notebooks', NULL,
        NULL, 'Code notebook management', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        title = EXCLUDED.title, 
        abbreviated_caption = EXCLUDED.abbreviated_caption, 
        description = EXCLUDED.description, 
        url = EXCLUDED.url, 
        sibling_order = EXCLUDED.sibling_order;
INSERT INTO "sqlpage_aide_navigation" (
        "namespace", "parent_path", "sibling_order", "path", "url", "caption", 
        "abbreviated_caption", "title", "description", "elaboration"
      ) VALUES (
        'prime', NULL, 35, 
        'console/migrations/index.sql', NULL, 'Migrations', NULL,
        NULL, 'Database migration management', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        title = EXCLUDED.title, 
        abbreviated_caption = EXCLUDED.abbreviated_caption, 
        description = EXCLUDED.description, 
        url = EXCLUDED.url, 
        sibling_order = EXCLUDED.sibling_order;
INSERT INTO "sqlpage_aide_navigation" (
        "namespace", "parent_path", "sibling_order", "path", "url", "caption", 
        "abbreviated_caption", "title", "description", "elaboration"
      ) VALUES (
        'prime', NULL, 99, 
        'console/about.sql', NULL, 'About', NULL,
        NULL, 'System information and statistics', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        title = EXCLUDED.title, 
        abbreviated_caption = EXCLUDED.abbreviated_caption, 
        description = EXCLUDED.description, 
        url = EXCLUDED.url, 
        sibling_order = EXCLUDED.sibling_order;
INSERT INTO "sqlpage_aide_navigation" (
        "namespace", "parent_path", "sibling_order", "path", "url", "caption", 
        "abbreviated_caption", "title", "description", "elaboration"
      ) VALUES (
        'prime', NULL, 40, 
        'console/statistics/index.sql', NULL, 'Statistics', NULL,
        NULL, 'Database performance and usage statistics', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        title = EXCLUDED.title, 
        abbreviated_caption = EXCLUDED.abbreviated_caption, 
        description = EXCLUDED.description, 
        url = EXCLUDED.url, 
        sibling_order = EXCLUDED.sibling_order;
INSERT INTO "sqlpage_aide_navigation" (
        "namespace", "parent_path", "sibling_order", "path", "url", "caption", 
        "abbreviated_caption", "title", "description", "elaboration"
      ) VALUES (
        'prime', NULL, 45, 
        'console/behavior/index.sql', NULL, 'Behavior', NULL,
        NULL, 'System behavior and configuration', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        title = EXCLUDED.title, 
        abbreviated_caption = EXCLUDED.abbreviated_caption, 
        description = EXCLUDED.description, 
        url = EXCLUDED.url, 
        sibling_order = EXCLUDED.sibling_order;;

-- Navigation INSERT statements;

INSERT INTO "sqlpage_aide_navigation" (
        "namespace", "parent_path", "sibling_order", "path", "url", "caption", 
        "abbreviated_caption", "title", "description", "elaboration"
      ) VALUES (
        'prime', NULL, 2, 
        'orchestration/index.sql', NULL, 'Orchestration', NULL,
        NULL, 'View orchestration sessions and performance metrics', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        title = EXCLUDED.title, 
        abbreviated_caption = EXCLUDED.abbreviated_caption, 
        description = EXCLUDED.description, 
        url = EXCLUDED.url, 
        sibling_order = EXCLUDED.sibling_order;;

-- Navigation INSERT statements;

INSERT INTO "sqlpage_aide_navigation" (
        "namespace", "parent_path", "sibling_order", "path", "url", "caption", 
        "abbreviated_caption", "title", "description", "elaboration"
      ) VALUES (
        'prime', NULL, 3, 
        'ur/index.sql', NULL, 'Uniform Resources', 'UR',
        NULL, 'Explore ingested uniform resources', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        title = EXCLUDED.title, 
        abbreviated_caption = EXCLUDED.abbreviated_caption, 
        description = EXCLUDED.description, 
        url = EXCLUDED.url, 
        sibling_order = EXCLUDED.sibling_order;;

-- Navigation INSERT statements;

INSERT INTO "sqlpage_aide_navigation" (
        "namespace", "parent_path", "sibling_order", "path", "url", "caption", 
        "abbreviated_caption", "title", "description", "elaboration"
      ) VALUES (
        'prime', NULL, 1, 
        'docs/index.sql', NULL, 'Docs', NULL,
        NULL, 'Explore surveilr functions and release notes', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        title = EXCLUDED.title, 
        abbreviated_caption = EXCLUDED.abbreviated_caption, 
        description = EXCLUDED.description, 
        url = EXCLUDED.url, 
        sibling_order = EXCLUDED.sibling_order;
INSERT INTO "sqlpage_aide_navigation" (
        "namespace", "parent_path", "sibling_order", "path", "url", "caption", 
        "abbreviated_caption", "title", "description", "elaboration"
      ) VALUES (
        'prime', NULL, 99, 
        'docs/release-notes.sql', NULL, 'Release Notes', NULL,
        NULL, 'surveilr releases details', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        title = EXCLUDED.title, 
        abbreviated_caption = EXCLUDED.abbreviated_caption, 
        description = EXCLUDED.description, 
        url = EXCLUDED.url, 
        sibling_order = EXCLUDED.sibling_order;
INSERT INTO "sqlpage_aide_navigation" (
        "namespace", "parent_path", "sibling_order", "path", "url", "caption", 
        "abbreviated_caption", "title", "description", "elaboration"
      ) VALUES (
        'prime', NULL, 2, 
        'docs/functions.sql', NULL, 'SQL Functions', NULL,
        NULL, 'surveilr specific SQLite functions for extensibilty', NULL
      ) ON CONFLICT (namespace, parent_path, path) DO UPDATE SET 
        title = EXCLUDED.title, 
        abbreviated_caption = EXCLUDED.abbreviated_caption, 
        description = EXCLUDED.description, 
        url = EXCLUDED.url, 
        sibling_order = EXCLUDED.sibling_order;;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'shell/shell.json', '''{
  "component": "shell",
  "title": "Resource Surveillance State Database (RSSD)",
  "icon": "",
  "favicon": "https://www.surveilr.com/assets/brand/favicon.ico",
  "image": "https://www.surveilr.com/assets/brand/surveilr-icon.png",
  "layout": "fluid",
  "fixed_top_menu": true,
  "link": "index.sql",
  "menu_item": [
    {
      "link": "index.sql",
      "title": "Home"
    }
  ],
  "javascript": [
    "https://cdn.jsdelivr.net/gh/highlightjs/cdn-release@11/build/highlight.min.js",
    "https://cdn.jsdelivr.net/gh/highlightjs/cdn-release@11/build/languages/sql.min.js",
    "https://cdn.jsdelivr.net/gh/highlightjs/cdn-release@11/build/languages/handlebars.min.js",
    "https://cdn.jsdelivr.net/gh/highlightjs/cdn-release@11/build/languages/json.min.js"
  ],
  "footer": "Resource Surveillance Web UI"
}''', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'shell/shell.sql', 'SELECT ''shell'' AS component,
      ''"Resource Surveillance State Database (RSSD)"'' AS title,
      ''""'' AS icon,
      ''"https://www.surveilr.com/assets/brand/favicon.ico"'' AS favicon,
      ''"https://www.surveilr.com/assets/brand/surveilr-icon.png"'' AS image,
      ''"fluid"'' AS layout,
      ''TRUE'' AS fixed_top_menu,
      ''"index.sql"'' AS link,
      ''[{"link":"index.sql","title":"Home"}]'' AS menu_item,
      ''["https://cdn.jsdelivr.net/gh/highlightjs/cdn-release@11/build/highlight.min.js","https://cdn.jsdelivr.net/gh/highlightjs/cdn-release@11/build/languages/sql.min.js","https://cdn.jsdelivr.net/gh/highlightjs/cdn-release@11/build/languages/handlebars.min.js","https://cdn.jsdelivr.net/gh/highlightjs/cdn-release@11/build/languages/json.min.js"]'' AS javascript,
      ''"Resource Surveillance Web UI"'' AS footer;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'index.sql', '-- Resource Surveillance Web UI Home
SELECT ''hero'' AS component,
    ''Resource Surveillance State Database (RSSD)'' AS title,
    ''Monitor, analyze, and manage your digital resources with comprehensive surveillance capabilities.'' AS description;

SELECT ''text'' AS component,
    ''## Welcome to surveilr

This web interface provides access to your Resource Surveillance State Database. Use the navigation menu to explore:

- **Console**: Administrative tools and system information
- **Uniform Resource**: Resource management and analysis  
- **Orchestration**: Workflow and process management
- **Documentation**: API documentation and help guides

'' AS contents_md;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/index.sql', 'WITH console_navigation_cte AS (
        SELECT COALESCE(abbreviated_caption, caption) AS caption, 
               COALESCE(url, path) AS path, 
               description 
          FROM sqlpage_aide_navigation 
         WHERE namespace = ''prime'' AND parent_path = ''console/index.sql'' 
         ORDER BY sibling_order)
    
    SELECT ''list'' AS component;
    SELECT caption as title, path as link, description
      FROM console_navigation_cte;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/info-schema/index.sql', 'SELECT ''title'' AS component, ''Tables'' as contents;
    SELECT ''table'' AS component, 1 AS search, 1 AS sort;
    SELECT table_name AS "Table", 
           ''[Schema]('' || info_schema_web_ui_path || '')'' AS "Info Schema", 
           ''[Content]('' || content_web_ui_path || '')'' AS "Content"
      FROM console_information_schema_table;

    SELECT ''title'' AS component, ''Views'' as contents;
    SELECT ''table'' AS component, 1 AS search, 1 AS sort;
    SELECT view_name AS "View", 
           ''[Schema]('' || info_schema_web_ui_path || '')'' AS "Info Schema", 
           ''[Content]('' || content_web_ui_path || '')'' AS "Content"
      FROM console_information_schema_view;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/info-schema/table.sql', 'SELECT ''breadcrumb'' AS component;
    SELECT ''Home'' as title, ''/'' as link;
    SELECT ''Console'' as title, ''/console/index.sql'' as link;
    SELECT ''Info Schema'' as title, ''/console/info-schema/index.sql'' as link;
    SELECT ($name || '' Table'') as title;

    SELECT ''title'' AS component, ($name || '' Table Structure'') as contents;
    SELECT ''table'' AS component;
    SELECT column_name AS "Column", 
           data_type AS "Type",
           is_primary_key AS "Primary Key",
           is_not_null AS "Not Null",
           default_value AS "Default"
      FROM console_information_schema_table
     WHERE table_name = $name;

    SELECT ''title'' AS component, ''Foreign Keys'' as contents, 2 as level;
    SELECT ''table'' AS component;
    SELECT column_name AS "Column", 
           foreign_key AS "References"
      FROM console_information_schema_table_col_fkey
     WHERE table_name = $name;

    SELECT ''title'' AS component, ''Indexes'' as contents, 2 as level;
    SELECT ''table'' AS component;
    SELECT column_name AS "Column Name", 
           index_name AS "Index Name"
      FROM console_information_schema_table_col_index
     WHERE table_name = $name;

    SELECT ''title'' AS component, ''SQL DDL'' as contents, 2 as level;
    SELECT ''code'' AS component;
    SELECT ''sql'' as language, (SELECT sql_ddl FROM console_information_schema_table WHERE table_name = $name) as contents;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/info-schema/view.sql', 'SELECT ''breadcrumb'' AS component;
    SELECT ''Home'' as title, ''/'' as link;
    SELECT ''Console'' as title, ''/console/index.sql'' as link;
    SELECT ''Info Schema'' as title, ''/console/info-schema/index.sql'' as link;
    SELECT ($name || '' View'') as title;

    SELECT ''title'' AS component, ($name || '' View Structure'') as contents;
    SELECT ''table'' AS component;
    SELECT column_name AS "Column", 
           data_type AS "Type"
      FROM console_information_schema_view
     WHERE view_name = $name;

    SELECT ''title'' AS component, ''SQL DDL'' as contents, 2 as level;
    SELECT ''code'' AS component;
    SELECT ''sql'' as language, (SELECT sql_ddl FROM console_information_schema_view WHERE view_name = $name) as contents;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/sqlpage-files/index.sql', 'SELECT ''title'' AS component, ''SQLPage Files'' as contents;
    SELECT ''table'' AS component, 1 AS search, 1 AS sort;
    SELECT path AS "Path", 
           caption AS "Caption",
           description AS "Description",
           ''[View]('' || path || '')'' AS "File"
      FROM sqlpage_files
     ORDER BY path;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/sqlpage-files/sqlpage-file.sql', 'SELECT ''breadcrumb'' AS component;
    SELECT ''Home'' as title, ''/'' as link;
    SELECT ''Console'' as title, ''/console/index.sql'' as link;
    SELECT ''SQLPage Files'' as title, ''/console/sqlpage-files/index.sql'' as link;
    SELECT $path as title;

    SELECT ''title'' AS component, ''SQLPage File Details'' as contents;
    SELECT ''table'' AS component;
    SELECT ''Path'' AS "Field", path AS "Value" FROM sqlpage_files WHERE path = $path
    UNION ALL
    SELECT ''Caption'' AS "Field", caption AS "Value" FROM sqlpage_files WHERE path = $path
    UNION ALL
    SELECT ''Description'' AS "Field", description AS "Value" FROM sqlpage_files WHERE path = $path;

    SELECT ''title'' AS component, ''File Content'' as contents, 2 as level;
    SELECT ''code'' AS component;
    SELECT ''sql'' as language, contents as contents FROM sqlpage_files WHERE path = $path;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/sqlpage-files/content.sql', 'SELECT ''title'' AS component, ''All SQLPage File Contents'' as contents;
    
    SELECT ''code'' AS component;
    SELECT ''sql'' as language, 
           GROUP_CONCAT(
             ''-- File: '' || path || char(10) || 
             ''-- Caption: '' || COALESCE(caption, ''N/A'') || char(10) ||
             ''-- Description: '' || COALESCE(description, ''N/A'') || char(10) ||
             contents || char(10) || char(10), 
             char(10) || ''-- '' || REPEAT(''-'', 50) || char(10) || char(10)
           ) as contents
    FROM sqlpage_files
    ORDER BY path;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/sqlpage-nav/index.sql', 'SELECT ''title'' AS component, ''SQLPage Navigation'' as contents;
    SELECT ''table'' AS component, 1 AS search, 1 AS sort;
    SELECT namespace AS "Namespace",
           path AS "Path", 
           caption AS "Caption",
           description AS "Description",
           parent_path AS "Parent Path",
           sibling_order AS "Order"
      FROM sqlpage_aide_navigation
     ORDER BY namespace, parent_path, sibling_order;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/notebooks/index.sql', 'SELECT ''title'' AS component, ''Code Notebooks'' as contents;
    SELECT ''table'' AS component, 1 AS search, 1 AS sort;
    SELECT notebook_name AS "Notebook",
           COUNT(*) AS "Cells",
           ''[View](console/notebooks/notebook-cell.sql?notebook='' || notebook_name || '')'' AS "Details"
      FROM code_notebook_cell
     GROUP BY notebook_name
     ORDER BY notebook_name;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/notebooks/notebook-cell.sql', 'SELECT ''breadcrumb'' AS component;
    SELECT ''Home'' as title, ''/'' as link;
    SELECT ''Console'' as title, ''/console/index.sql'' as link;
    SELECT ''Notebooks'' as title, ''/console/notebooks/index.sql'' as link;
    SELECT $notebook as title;

    SELECT ''title'' AS component, (''Notebook: '' || $notebook) as contents;
    SELECT ''table'' AS component, 1 AS search, 1 AS sort;
    SELECT cell_name AS "Cell Name",
           kernel AS "Kernel",
           LEFT(interpretable_code, 100) || CASE WHEN LENGTH(interpretable_code) > 100 THEN ''...'' ELSE '''' END AS "Code Preview",
           created_at AS "Created"
      FROM code_notebook_cell
     WHERE notebook_name = $notebook
     ORDER BY cell_name;

    SELECT ''title'' AS component, ''Cell Details'' as contents, 2 as level;
    SELECT ''table'' AS component;
    SELECT cell_name AS "Cell",
           ''code'' AS component,
           ''sql'' as language,
           interpretable_code as contents
      FROM code_notebook_cell
     WHERE notebook_name = $notebook
     ORDER BY cell_name;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/migrations/index.sql', 'SELECT ''title'' AS component, ''Database Migrations'' as contents;
    SELECT ''table'' AS component, 1 AS search, 1 AS sort;
    SELECT notebook_name AS "Migration Notebook",
           cell_name AS "Cell",
           ''[View](console/migrations/notebook-cell.sql?notebook='' || notebook_name || ''&cell='' || cell_name || '')'' AS "Details"
      FROM code_notebook_sql_cell_migratable_version
     ORDER BY notebook_name, cell_name;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/migrations/notebook-cell.sql', 'SELECT ''breadcrumb'' AS component;
    SELECT ''Home'' as title, ''/'' as link;
    SELECT ''Console'' as title, ''/console/index.sql'' as link;
    SELECT ''Migrations'' as title, ''/console/migrations/index.sql'' as link;
    SELECT ($notebook || ''/'' || $cell) as title;

    SELECT ''title'' AS component, ''Migration Cell Details'' as contents;
    SELECT ''code'' AS component;
    SELECT ''sql'' as language, interpretable_code as contents
      FROM code_notebook_sql_cell_migratable_version
     WHERE notebook_name = $notebook AND cell_name = $cell;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/about.sql', 'SELECT ''title'' AS component, ''System Information'' as contents;
    
    SELECT ''table'' AS component;
    SELECT ''Database Size (MB)'' AS "Metric", db_size_mb AS "Value" FROM rssd_statistics_overview
    UNION ALL
    SELECT ''Database Size (GB)'' AS "Metric", db_size_gb AS "Value" FROM rssd_statistics_overview
    UNION ALL
    SELECT ''Total Tables'' AS "Metric", total_tables AS "Value" FROM rssd_statistics_overview
    UNION ALL
    SELECT ''Total Views'' AS "Metric", total_views AS "Value" FROM rssd_statistics_overview
    UNION ALL
    SELECT ''Total Indexes'' AS "Metric", total_indexes AS "Value" FROM rssd_statistics_overview
    UNION ALL
    SELECT ''Total Triggers'' AS "Metric", total_triggers AS "Value" FROM rssd_statistics_overview;

    SELECT ''title'' AS component, ''Table Statistics'' as contents, 2 as level;
    SELECT ''table'' AS component, 1 AS search, 1 AS sort;
    SELECT table_name AS "Table Name",
           total_columns AS "Columns",
           total_indexes AS "Indexes", 
           foreign_keys AS "Foreign Keys",
           table_size_mb AS "Size (MB)"
      FROM rssd_table_statistic
     ORDER BY table_size_mb DESC;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/statistics/index.sql', 'SELECT ''title'' AS component, ''Database Statistics'' as contents;
    
    SELECT ''table'' AS component;
    SELECT table_name AS "Table",
           table_size_mb AS "Size (MB)"
      FROM rssd_table_statistic
     WHERE table_size_mb > 0
     ORDER BY table_size_mb DESC
     LIMIT 20;

    SELECT ''title'' AS component, ''System Overview'' as contents, 2 as level;
    SELECT ''table'' AS component;
    SELECT ''Database Size (MB)'' AS "Metric", db_size_mb AS "Value" FROM rssd_statistics_overview
    UNION ALL
    SELECT ''Total Tables'' AS "Metric", total_tables AS "Value" FROM rssd_statistics_overview
    UNION ALL
    SELECT ''Total Views'' AS "Metric", total_views AS "Value" FROM rssd_statistics_overview;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/behavior/index.sql', 'SELECT ''title'' AS component, ''System Behavior Configuration'' as contents;
    
    SELECT ''text'' AS component, 
           ''Monitor and configure system behaviors, policies, and rules.'' AS contents_md;
    
    SELECT ''table'' AS component;
    SELECT ''Feature'' AS "Area",
           ''Status'' AS "Status",
           ''Details'' AS "Description"
    WHERE 1=0;  -- Placeholder for behavior data', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/behavior/behavior-detail.sql', 'SELECT ''breadcrumb'' AS component;
    SELECT ''Home'' as title, ''/'' as link;
    SELECT ''Console'' as title, ''/console/index.sql'' as link;
    SELECT ''Behavior'' as title, ''/console/behavior/index.sql'' as link;
    SELECT $behavior as title;

    SELECT ''title'' AS component, ''Behavior Details'' as contents;
    SELECT ''text'' AS component, 
           ''Detailed configuration for: '' || $behavior AS contents_md;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/content/action/regenerate-auto.sql', 'SELECT ''title'' AS component, ''Regenerate Auto-generated Content'' as contents;
    
    SELECT ''text'' AS component,
           ''This action will regenerate auto-generated database content.'' AS contents_md;
    
    SELECT ''alert'' AS component;
    SELECT ''This is a utility endpoint for regenerating content.'' AS description;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/content/table/code_notebook_cell.sql', 'SELECT ''breadcrumb'' AS component;
    SELECT ''Home'' as title, ''/'' as link;
    SELECT ''Console'' as title, ''/console/index.sql'' as link;
    SELECT ''Content'' as title;
    SELECT ''code_notebook_cell table'' as title;

    SELECT ''title'' AS component, ''Code Notebook Cell Content'' as contents;
    SELECT ''table'' AS component, 1 AS search, 1 AS sort;
    SELECT code_notebook_cell_id AS "ID",
           notebook_name AS "Notebook", 
           cell_name AS "Cell",
           kernel AS "Kernel",
           LEFT(interpretable_code, 100) || ''...'' AS "Code Preview",
           created_at AS "Created"
      FROM code_notebook_cell
     ORDER BY created_at DESC;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/content/table/sqlpage_files.sql', 'SELECT ''breadcrumb'' AS component;
    SELECT ''Home'' as title, ''/'' as link;
    SELECT ''Console'' as title, ''/console/index.sql'' as link;
    SELECT ''Content'' as title;
    SELECT ''sqlpage_files table'' as title;

    SELECT ''title'' AS component, ''SQLPage Files Content'' as contents;
    SELECT ''table'' AS component, 1 AS search, 1 AS sort;
    SELECT path AS "Path",
           caption AS "Caption",
           description AS "Description", 
           LEFT(contents, 100) || ''...'' AS "Content Preview",
           last_modified AS "Modified"
      FROM sqlpage_files
     ORDER BY last_modified DESC;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/content/table/sqlpage_aide_navigation.sql', 'SELECT ''breadcrumb'' AS component;
    SELECT ''Home'' as title, ''/'' as link;
    SELECT ''Console'' as title, ''/console/index.sql'' as link;
    SELECT ''Content'' as title;
    SELECT ''sqlpage_aide_navigation table'' as title;

    SELECT ''title'' AS component, ''SQLPage Navigation Content'' as contents;
    SELECT ''table'' AS component, 1 AS search, 1 AS sort;
    SELECT namespace AS "Namespace",
           path AS "Path",
           caption AS "Caption",
           parent_path AS "Parent Path",
           sibling_order AS "Order",
           description AS "Description"
      FROM sqlpage_aide_navigation
     ORDER BY namespace, parent_path, sibling_order;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/content/table/surveilr_function_doc.sql', 'SELECT ''breadcrumb'' AS component;
    SELECT ''Home'' as title, ''/'' as link;
    SELECT ''Console'' as title, ''/console/index.sql'' as link;
    SELECT ''Content'' as title;
    SELECT ''surveilr_function_doc table'' as title;

    SELECT ''title'' AS component, ''Surveilr Function Documentation'' as contents;
    SELECT ''table'' AS component, 1 AS search, 1 AS sort;
    SELECT name AS "Function Name",
           version AS "Version",
           description AS "Description",
           return_type AS "Return Type"
      FROM surveilr_function_doc
     ORDER BY name;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/content/table/code_notebook_kernel.sql', 'SELECT ''breadcrumb'' AS component;
    SELECT ''Home'' as title, ''/'' as link;
    SELECT ''Console'' as title, ''/console/index.sql'' as link;
    SELECT ''Content'' as title;
    SELECT ''code_notebook_kernel table'' as title;

    SELECT ''title'' AS component, ''Code Notebook Kernels'' as contents;
    SELECT ''table'' AS component, 1 AS search, 1 AS sort;
    SELECT code_notebook_kernel_id AS "ID",
           kernel_name AS "Kernel Name",
           description AS "Description",
           mime_type AS "MIME Type"
      FROM code_notebook_kernel
     ORDER BY kernel_name;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/content/table/code_notebook_state.sql', 'SELECT ''breadcrumb'' AS component;
    SELECT ''Home'' as title, ''/'' as link;
    SELECT ''Console'' as title, ''/console/index.sql'' as link;
    SELECT ''Content'' as title;
    SELECT ''code_notebook_state table'' as title;

    SELECT ''title'' AS component, ''Code Notebook State'' as contents;
    SELECT ''table'' AS component, 1 AS search, 1 AS sort;
    SELECT code_notebook_state_id AS "ID",
           from_state AS "From State",
           to_state AS "To State",
           transition_reason AS "Reason",
           transitioned_at AS "Transitioned At"
      FROM code_notebook_state
     ORDER BY transitioned_at DESC;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/content/view/code_notebook_cell_latest.sql', 'SELECT ''breadcrumb'' AS component;
    SELECT ''Home'' as title, ''/'' as link;
    SELECT ''Console'' as title, ''/console/index.sql'' as link;
    SELECT ''Content'' as title;
    SELECT ''code_notebook_cell_latest view'' as title;

    SELECT ''title'' AS component, ''Latest Code Notebook Cells'' as contents;
    SELECT ''table'' AS component, 1 AS search, 1 AS sort;
    SELECT notebook_name AS "Notebook",
           cell_name AS "Cell Name", 
           LEFT(interpretable_code, 100) || ''...'' AS "Code Preview",
           created_at AS "Created"
      FROM code_notebook_cell_latest
     ORDER BY created_at DESC;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/content/view/code_notebook_sql_cell_migratable_version.sql', 'SELECT ''breadcrumb'' AS component;
    SELECT ''Home'' as title, ''/'' as link;
    SELECT ''Console'' as title, ''/console/index.sql'' as link;
    SELECT ''Content'' as title;
    SELECT ''code_notebook_sql_cell_migratable_version view'' as title;

    SELECT ''title'' AS component, ''Migratable SQL Cell Versions'' as contents;
    SELECT ''table'' AS component, 1 AS search, 1 AS sort;
    SELECT notebook_name AS "Notebook",
           cell_name AS "Cell Name",
           interpretable_code_hash AS "Code Hash",
           is_idempotent AS "Idempotent",
           version_timestamp AS "Version"
      FROM code_notebook_sql_cell_migratable_version
     ORDER BY version_timestamp DESC;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'console/content/view/console_content_tabular.sql', 'SELECT ''breadcrumb'' AS component;
    SELECT ''Home'' as title, ''/'' as link;
    SELECT ''Console'' as title, ''/console/index.sql'' as link;
    SELECT ''Content'' as title;
    SELECT ''console_content_tabular view'' as title;

    SELECT ''title'' AS component, ''Console Tabular Content Overview'' as contents;
    SELECT ''table'' AS component, 1 AS search, 1 AS sort;
    SELECT tabular_nature AS "Type",
           tabular_name AS "Name",
           info_schema_link_abbrev_md AS "Schema",
           content_web_ui_link_abbrev_md AS "Content"
      FROM console_content_tabular
     ORDER BY tabular_nature, tabular_name;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'orchestration/index.sql', 'SELECT ''title'' AS component, ''Orchestration Sessions'' as contents;
    
    SELECT ''table'' AS component, 1 AS search, 1 AS sort;
    SELECT 
        orchestration_session_id AS "Session ID",
        orchestration_nature AS "Nature",
        orch_started_at AS "Started At",
        orch_finished_at AS "Finished At",
        duration_days AS "Duration (Days)"
    FROM orchestration_session_duration
    ORDER BY orch_started_at DESC;

    SELECT ''title'' AS component, ''Success Rates by Nature'' as contents, 2 as level;
    SELECT ''table'' AS component;
    SELECT 
        orchestration_nature AS "Orchestration Nature",
        total_sessions AS "Total Sessions",
        successful_sessions AS "Successful",
        success_rate_percentage || ''%'' AS "Success Rate"
    FROM orchestration_success_rate;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'orchestration/info-schema.sql', 'SELECT ''title'' AS component, ''Orchestration Information Schema'' as contents;
    
    SELECT ''text'' AS component,
    ''This page provides detailed schema information for orchestration-related tables.'' AS contents_md;

    SELECT ''title'' AS component, ''Sessions by Device'' as contents, 2 as level;
    SELECT ''table'' AS component;
    SELECT 
        device_name AS "Device Name",
        total_sessions AS "Total Sessions", 
        completed_sessions AS "Completed",
        failed_sessions AS "Failed"
    FROM orchestration_session_by_device;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'ur/index.sql', 'SELECT ''title'' AS component, ''Uniform Resources Overview'' as contents;
    
    SELECT ''card'' AS component;
    SELECT 
        ''File Resources'' AS title,
        ''Browse ingested files and their metadata'' AS description,
        ''/ur/uniform-resource-files.sql'' AS link;
    SELECT 
        ''IMAP Resources'' AS title,
        ''Browse ingested IMAP email accounts and messages'' AS description,
        ''/ur/uniform-resource-imap-account.sql'' AS link;
    
    SELECT ''title'' AS component, ''Recent Uniform Resources'' as contents, 2 as level;
    SELECT ''table'' AS component, 1 AS search, 1 AS sort;
    SELECT 
        uniform_resource_id AS "Resource ID",
        nature AS "Nature",
        uri AS "URI",
        size_bytes AS "Size (Bytes)",
        created_at AS "Created At"
    FROM uniform_resource
    ORDER BY created_at DESC
    LIMIT 100;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'ur/info-schema.sql', 'SELECT ''title'' AS component, ''Uniform Resource Information Schema'' as contents;
    
    SELECT ''text'' AS component,
    ''This page provides detailed schema information for uniform resource tables and their relationships.'' AS contents_md;

    SELECT ''title'' AS component, ''Uniform Resource Statistics'' as contents, 2 as level;
    SELECT ''table'' AS component;
    SELECT 
        nature AS "Resource Nature",
        COUNT(*) AS "Count",
        AVG(size_bytes) AS "Average Size (Bytes)",
        SUM(size_bytes) AS "Total Size (Bytes)"
    FROM uniform_resource
    GROUP BY nature
    ORDER BY COUNT(*) DESC;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'ur/uniform-resource-files.sql', 'SELECT ''title'' AS component, ''File Uniform Resources'' as contents;
    
    SELECT ''table'' AS component, 1 AS search, 1 AS sort;
    SELECT 
        uniform_resource_id AS "Resource ID",
        nature AS "Nature",
        source_path AS "Source Path",
        file_path_rel AS "File Path",
        size_bytes AS "Size (Bytes)"
    FROM uniform_resource_file
    ORDER BY uniform_resource_id DESC;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'ur/uniform-resource-imap-account.sql', 'SELECT ''title'' AS component, ''IMAP Account Resources'' as contents;
    
    SELECT ''table'' AS component, 1 AS search, 1 AS sort;
    SELECT 
        ur_ingest_session_imap_account_id AS "Account ID",
        email AS "Email Address",
        ''[Folders](/ur/uniform-resource-imap-folder.sql?account_id='' || ur_ingest_session_imap_account_id || '')'' AS "View Folders"
    FROM uniform_resource_imap
    GROUP BY ur_ingest_session_imap_account_id, email
    ORDER BY email;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'ur/uniform-resource-imap-folder.sql', 'SELECT ''breadcrumb'' AS component;
    SELECT ''Home'' as title, ''/'' as link;
    SELECT ''Uniform Resources'' as title, ''/ur/index.sql'' as link;
    SELECT ''IMAP Accounts'' as title, ''/ur/uniform-resource-imap-account.sql'' as link;
    SELECT ''Folder: '' || $folder_name as title;

    SELECT ''title'' AS component, ''IMAP Folder: '' || COALESCE($folder_name, ''All Folders'') as contents;
    
    SELECT ''table'' AS component, 1 AS search, 1 AS sort;
    SELECT 
        ur_ingest_session_imap_acct_folder_id AS "Folder ID",
        email AS "Email Account",
        folder_name AS "Folder Name",
        ''[Messages](/ur/uniform-resource-imap-mail-list.sql?folder_id='' || ur_ingest_session_imap_acct_folder_id || '')'' AS "View Messages"
    FROM uniform_resource_imap
    WHERE ($account_id IS NULL OR ur_ingest_session_imap_account_id = $account_id)
      AND ($folder_name IS NULL OR folder_name = $folder_name)
    GROUP BY ur_ingest_session_imap_acct_folder_id, email, folder_name
    ORDER BY email, folder_name;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'ur/uniform-resource-imap-mail-list.sql', 'SELECT ''breadcrumb'' AS component;
    SELECT ''Home'' as title, ''/'' as link;
    SELECT ''Uniform Resources'' as title, ''/ur/index.sql'' as link;
    SELECT ''IMAP Accounts'' as title, ''/ur/uniform-resource-imap-account.sql'' as link;
    SELECT ''Messages'' as title;

    SELECT ''title'' AS component, ''IMAP Messages'' as contents;
    
    SELECT ''table'' AS component, 1 AS search, 1 AS sort;
    SELECT 
        message_id AS "Message ID",
        email AS "Email Account",
        folder_name AS "Folder",
        subject AS "Subject",
        ''[View](/ur/uniform-resource-imap-mail-detail.sql?message_id='' || ur_ingest_session_imap_acct_folder_message_id || '')'' AS "Details"
    FROM uniform_resource_imap
    WHERE ($folder_id IS NULL OR ur_ingest_session_imap_acct_folder_id = $folder_id)
    ORDER BY ur_ingest_session_imap_acct_folder_message_id DESC;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'ur/uniform-resource-imap-mail-detail.sql', 'SELECT ''breadcrumb'' AS component;
    SELECT ''Home'' as title, ''/'' as link;
    SELECT ''Uniform Resources'' as title, ''/ur/index.sql'' as link;
    SELECT ''IMAP Messages'' as title, ''/ur/uniform-resource-imap-mail-list.sql'' as link;
    SELECT ''Message: '' || $message_id as title;

    SELECT ''title'' AS component, ''IMAP Message Details'' as contents;
    
    SELECT ''table'' AS component;
    SELECT 
        ''Message ID'' AS "Field",
        message_id AS "Value"
    FROM uniform_resource_imap
    WHERE ur_ingest_session_imap_acct_folder_message_id = $message_id
    UNION ALL
    SELECT 
        ''Subject'' AS "Field",
        subject AS "Value"
    FROM uniform_resource_imap
    WHERE ur_ingest_session_imap_acct_folder_message_id = $message_id
    UNION ALL
    SELECT 
        ''Email Account'' AS "Field",
        email AS "Value"
    FROM uniform_resource_imap
    WHERE ur_ingest_session_imap_acct_folder_message_id = $message_id
    UNION ALL
    SELECT 
        ''Folder'' AS "Field",
        folder_name AS "Value"
    FROM uniform_resource_imap
    WHERE ur_ingest_session_imap_acct_folder_message_id = $message_id;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'docs/index.sql', 'WITH navigation_cte AS (
      SELECT COALESCE(title, caption) as title, description
      FROM sqlpage_aide_navigation
      WHERE namespace = ''prime'' AND path = ''/docs/index.sql''
    )
    SELECT ''list'' AS component, title, description
    FROM navigation_cte;
    
    SELECT caption as title, ''/'' || COALESCE(url, path) as link, description
    FROM sqlpage_aide_navigation
    WHERE namespace = ''prime'' AND parent_path = ''/docs/index.sql''
    ORDER BY sibling_order;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'docs/release-notes.sql', 'SELECT ''title'' AS component, ''Release Notes for surveilr Versions'' as contents;
    ''
            SELECT ''''foldable'''' as component;
            SELECT ''''v1.8.11'''' as title, ''''# `surveilr ` v1.8.11 Release Notes


##  🎉 New Feature: Automatic Document Processing & Metadata Extraction

## 🚀 What''''''''s New

Surveilr now automatically extracts metadata and converts documents to markdown during ingestion - no configuration
required!

Supported File Types

- PDF files: Full metadata extraction + markdown conversion
- DOCX files: Full metadata extraction + markdown conversion
- Images (PNG, JPEG, GIF, etc.): Metadata extraction (dimensions, format, file size)'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.8.9'''' as title, ''''# `surveilr ` v1.8.9 Release Notes

## 🚀 What''''''''s New

### **1. Surveilr ingestion Improvements**
- Image Ingestion Support - Fixed issues with image format ingestion during file processing
- GitHub API Rate Limiting - Enhanced rate limiting handling for GitHub PLM integration

### **2. Dependencies Update**
- OIDC/SSO Support - Added OpenID Connect and Single Sign-On support for surveilr web UI
- SQLPage Upgrade - Updated to latest SQLPage version'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.8.8'''' as title, ''''# `surveilr ` v1.8.8 Release Notes

## 🚀 What''''''''s New

### **1. Bug-fixes**
## Ingestion & PLM Issues (#320)
  - Fixed TLS crypto provider initialization issues
  - Fixed ingestion PLM issues with github
## CSV Transform Issues (#194)
  - Fixed CSV transform duplicate detection issues
## File Carving (#299)
  - Fixed file carving functionality'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.8.5'''' as title, ''''# `surveilr ` v1.8.5 Release Notes

## 🚀 What''''''''s New
### **1. Surveilr ingestion Improvements**
Prevent Duplication of Records in surveilr ingest files --csv-transform-auto Command

### **2. Changes to Osquery-ms**
- Platform Consistency: Darwin is the actual kernel name that macOS runs on, making it more technically
  accurate
- OSQuery Compatibility: Aligns with osquery''''''''s internal platform detection which uses "darwin"'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.8.4'''' as title, ''''# `surveilr ` v1.8.4 Release Notes

## 🚀 What''''''''s New
### **1. Surveilr ingestion Improvements**
Automatically detects and adds missing columns during surveilr ingestion.

### **2. Installation Config**
-The mac archive no longer contains a nested folder — you can now upgrade surveilr by running surveilr upgrade
-This fixes installation issues with scripts like install.ps1 and allows surveilr.exe to run immediately after extraction.'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.8.3'''' as title, ''''# `surveilr ` v1.8.3 Release Notes

## 🚀 What''''''''s New
### **1. Admin Merge Improvements**
Automatically detects and adds missing columns during database schema merging.

### **2. Markdown Transformation Enhancements**
Introduced transform-md for parsing Markdown files and converting them into structured JSON.
Added support for Markdown querying using --md-select with the mdq library.'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.8.2'''' as title, ''''# `surveilr ` v1.8.2 Release Notes

---

## 🚀 What''''''''s New

### **1. surveilr osquery-ms` Server**
- Significant enhancements and a complete overhaul of the file carving architecture in osQuery MS server'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.8.1'''' as title, ''''# `surveilr` v1.8.1 Release Notes

---

## 🚀 What''''''''s New

### **1. `sureilr osquery-ms` Server**
- Added distributed queries and file carving to the server.

'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.8.0'''' as title, ''''# `surveilr` v1.8.0 Release Notes

---

## 🚀 What''''''''s New

### **1. SQLPage**
- Updated SQLPage to the latest version, `v0.34.0`, ensuring compatibility and access to the newest features and bug fixes.

### 2. Introduced `surveilr_notebook_cell_exec`
`surveilr_notebook_cell_exec` is a function designed to execute queries stored in `code_notebook_cell`s against the RSSD. This is the SQLite function equivalent of the `surveilr notebook cat` command which only outputs the content of the `code_notebook_cell`, this function on other hand, executes it. It takes two arguments, the `notebook_name` and the `cell_name` and it returns either `true` or `false` to denote if the execution was succesful.

## Bug Fixes
1. Fixed the SQL query issue when `--persist-raw-logs` is passed to the `surveilr osquery-ms` server.
'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.7.25'''' as title, ''''# `surveilr` v1.7.13 Release Notes

This release aims to improve the `surveilr osquery-ms` server; no new features or bug fixes were added.'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.7.16'''' as title, ''''# `surveilr` v1.7.16 Release Notes

## Bug Fixes
1. Enhanced the CSV transform functionality to correctly include partyID for each ingested CSV table when provided.

2. Resolved an issue where ingesting multiple CSV files with the same name from different folders resulted in data loss. Now, all files are consolidated into a single table while preserving distinct data sources with the partyID field.'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.7.13'''' as title, ''''# `surveilr` v1.7.13 Release Notes

This release aims to improve the `surveilr osquery-ms` server; no new features or bug fixes were added.'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.7.12'''' as title, ''''# `surveilr` v1.7.12 Release Notes

## 🚀 What''''''''s New

### 1. `surveilr osquery-ms` Server
The server has been fully setup, configured with boundaries and the corresponding WebUI, fully configurable with `code_notebooks`.'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.7.11'''' as title, ''''# `surveilr` v1.7.11 Release Notes

## 🚀 What''''''''s New

### 1. Upgraded SQLPage
SQLPage has been updated to version 0.33.1, aligning with the latest releases.

## Bug Fixes
### 1. `surveilr admin merge`
- Added recent and new tables to the merge structure ensuring all tables in each RSSD are present in the final merged RSSD.'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.7.10'''' as title, ''''# `surveilr` v1.7.10 Release Notes

## 🚀 What''''''''s New

### 1. Enhancing `surveilr`''''''''s osQuery Management Server
- Added support for boundaries to enable grouping of nodes for better viewing
'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.7.9'''' as title, ''''# `surveilr` v1.7.9 Release Notes

## 🚀 What''''''''s New

### 1. Enhancing `surveilr`''''''''s osQuery Management Server
- Introduced a new flag `--keep-status-logs` to indicate whether the server should store status logs received from osQuery in the RSSD.'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.7.8'''' as title, ''''# `surveilr` v1.7.8 Release Notes

This release focuses on enhancing the `surveilr osquery-ms` UI by adding new tables and optimizing data management. No bugs were fixed or new features introduced. Please review the Web UI for updates.
'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.7.7'''' as title, ''''# `surveilr` v1.7.7 Release Notes

This release aims to improve the `surveilr osquery-ms` server; no new features or bug fixes were added.'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.7.6'''' as title, ''''# `surveilr` v1.7.6 Release Notes

---

## 🚀 Bug Fixes

### 1. `surveilr` Bootstrap SQL
This release fixes the "no such table: device" error introduced in the previous version by propagating any erroors during the SQL initialization of the RSSD with `surveilr`.'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.7.5'''' as title, ''''# `surveilr` v1.7.5 Release Notes

---


### 🆕 **New Features**
- **osQuery Management Server Integration**:  
  - `surveilr` now acts as a management layer for osQuery, enabling secure and efficient monitoring of infrastructure.
  - Supports remote configuration, logging, and query execution for osQuery nodes.

- **Behavior & Notebooks Support**:  
  - Introduced **Notebooks**, which store predefined queries in the `code_notebook_cell` table.
  - **Behaviors** allow defining and managing query execution for different node groups.

- **Secure Node Enrollment**:  
  - Nodes authenticate using an **enrollment secret key** (`SURVEILR_OSQUERY_MS_ENROLL_SECRET`).
  - Secure communication via **TLS certificates** (`cert.pem`, `key.pem`).

- **Automated Query Execution**:  
  - Default queries from **"osQuery Management Server (Prime)"** execute automatically.
  - Custom notebooks and queries can be added dynamically via SQL.

- **Centralized Logging & Config Fetching**:  
  - Osquery logs and configurations are fetched via TLS endpoints (`/logger`, `/config`).
  - All communication is secured using **server-side TLS certificates**.

- **Web UI for Query Results Visualization**:  
  - `surveilr web-ui` provides an intuitive dashboard to inspect query results across enrolled nodes.
  - Simply start with `surveilr web-ui -p 3050 --host <server-ip>`.'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.7.1'''' as title, ''''# `surveilr` v1.7.1 Release Notes

---

## 🚀 What''''''''s New

### 1. Enhancing `surveilr`''''''''s osQuery Management Server
- Introduced a new flag--behavior` or `-b` to specify behavior name to queries to run automatically enrolled nodes.
- a new SQLite function called `surveilr_osquery_ms_create_behaviour` to facilitate the creation of behaviors, making process smooth and easy.

### Example
When starting the `surveilr osquery-ms` server without passing a behavior, a default behavior with the following query configuration is created:
```json
{
  "surveilr-cli": {
    ...
    "osquery_ms": {
      "tls_proc": {
 "query": "select * from processes",
        "interval": 60
      }
    }
  }
}
```
To use a behavior with the `surveilr` osQuery management server first create a behavior using the new function: 
```bash
surveilr shell --cmd "select surveil_osquery_ms_create_behaviour(''''''''-behaviour'''''''', ''''''''{\"tls_proc\": {\"query\": \"select * from processes\", \"interval\": 60}, \"routes\": {\"query\": \"SELECT * FROM routes WHERE destination = ''''''''''''''''::1''''''''''''''''\", \"interval\": 60}}'''''''');"
```
Then, pass that behavior to the server by:

```bash
surveilr osquery-ms --cert ./cert.pem --key ./key.pem --enroll-secret "<secret>" -b "initial-behaviour"
```'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.7.0'''' as title, ''''# `surveilr` v1.7.0 Release Notes

---

## 🚀 What''''''''s New

### **1. `surveilr` OSQuery Management Server**
Introducing Osquery Management Server using `surveilr`, enabling secure and centralized monitoring of your infrastructure. The setup ensures secure node enrollment through TLS authentication and secret keys, allowing only authorized devices to connect. Users can easily configure and manage node behaviors dynamically via `surveilr`’s behavior tables.

### **2. OpenDAL Dropbox Integration**
The `surveilr_udi_dal_dropbox` SQLite function, is a powerful new virtual table module that enables seamless interaction with Dropbox files directly within your SQL queries. This module allows users to access and query comprehensive file metadata, including name, path, size, last modified timestamp, content, and more, within specified directories.'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.6.0'''' as title, ''''# `surveilr` v1.6.0 Release Notes

---

## 🚀 What''''''''s New

### **1. SQLPage**
- Updated SQLPage to the latest version, ensuring compatibility and access to the newest features and bug fixes.'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.5.11'''' as title, ''''# `surveilr` v1.5.11 Release Notes

---

### Overview
This release includes updates to dependencies, bug fixes, and performance improvements to enhance stability and functionality.'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.5.10'''' as title, ''''# `surveilr` v1.5.9 Release Notes

---

## 🚀 Bug Fixes

### **1. WebUI Page for About**
- A dedicated About page has been added in the WebUI to visualize the response of `surveilr doctor`:
  - **Dependencies Table**:
    - The display of versions and their generation process has been fixed.
  - **Diagnostic Views**:
    - A new section has been added to display the contents and details of all views prefixed with `surveilr_doctor*`, facilitating the of details and logs for diagnostics.'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.5.8'''' as title, ''''# `surveilr` v1.5.8 Release Notes 🎉

---

### **1. WebUI Page for About**
- Added a dedicated About page in the WebUI visiualizing the response of `surveilr doctor`:
  - **Dependencies Table**:
    - Displays the versions of `sqlpage`, `rusqlite`, and `pgwire` in a table.
  - **Extensions List**:
    - Lists all synamic and static extensions .
  - **Capturable executables**:
    - Lists all capturable executables that were found in the `PATH`.
  - **Env variables**
    - Captures all environment variables starting with `SURVEILR_` and `SQLPAGE_`.'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.5.6'''' as title, ''''# `surveilr` v1.5.6 Release Notes 🎉

---

## 🚀 What''''''''s New
### **1. Enhanced Diagnostics Command**
- **`surveilr doctor` Command Improvements**:
  - **Dependencies Check**:
    - Verifies versions of critical dependencies: `Deno`, `Rustc`, and `SQLite`.
    - Ensures dependencies meet minimum version requirements for seamless functionality.
  - **Capturable Executables Detection**:
    - Searches for executables in the `PATH` matching `surveilr-doctor*.*`.
    - Executes these executables, assuming their output is in JSON format, and integrates their results into the diagnostics report.
  - **Database Views Analysis**:
    - Queries all views starting with the prefix `surveilr_doctor_` in the specified RSSD.
    - Displays their contents in tabular format for comprehensive insights.

---

### **2. JSON Mode**
- Added a `--json` flag to the `surveilr doctor` command.
  - Outputs the entire diagnostics report, including versions, extensions, and database views, in structured JSON format.

---

### **3. WebUI Page for Diagnostics**
- Added a dedicated page in the WebUI for the `surveilr doctor` diagnostics:
  - **Versions Table**:
    - Displays the versions of `Deno`, `Rustc`, and `SQLite` in a table.
  - **Extensions List**:
    - Lists all detected extensions.
  - **Database Views Content**:
    - Automatically identifies and displays the contents of views starting with `surveilr_doctor_` in individual tables.'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.5.5'''' as title, ''''# `surveilr` v1.5.5 Release Notes 🎉

---

## 🚀 What''''''''s New

### Virtual Table: `surveilr_function_docs`

**Description**  
The `surveilr_function_docs` virtual table offers a structured method to query metadata about `surveilr` SQLite functions registered in the system.

**Columns**  
- `name` (`TEXT`): The function''''''''s name.
- `description` (`TEXT`): A concise description of the function''''''''s purpose.
- `parameters` (`JSON`): A JSON object detailing the function''''''''s parameters, including:
  - `name`: The name of the parameter.
  - `data_type`: The parameter''''''''s expected data type.
  - `description`: An explanation of the parameter''''''''s role.
- `return_type` (`TEXT`): The function''''''''s return type.
- `introduced_in_version` (`TEXT`): The version in which the function was first introduced.

**Use Cases**  
- Utilized in the Web UI for generating documentation on the functions.

---

### Virtual Table: `surveilr_udi_dal_fs`

**Description**  
The `surveilr_udi_dal_fs` virtual table acts as an abstraction layer for interacting with the file system. It enables users to list and examine file metadata in a structured, SQL-friendly manner. This table can list files and their metadata recursively from a specified path.

**Columns**  
- `name` (`TEXT`): The file''''''''s name.
- `path` (`TEXT`): The complete file path.
- `last_modified` (`TEXT`): The file''''''''s last modified timestamp, when available.
- `content` (`BLOB`): The content of the file (optional).
- `size` (`INTEGER`): The size of the file in bytes.
- `content_type` (`TEXT`): The MIME type of the file or an inferred content type (e.g., based on the extension).
- `digest` (`TEXT`): The MD5 digest of the file, if available.
- `arg_path` (`TEXT`, hidden): The base path for querying files, specified in the `filter` method.

**Key Features**  
- Lists files recursively from a specified directory.
- Facilitates metadata extraction, such as file size, last modified timestamp, and MDhash).

---

### Virtual Table: `surveilr_udi_dal_s3`

**Description**  
The `surveilr_udi_dal_s3` virtual table is an abstraction layer that interacts with the S3 bucket in a given region. It allows listing and inspecting file metadata in a structured, SQL-accessible way.

**Columns**  
- `name` (`TEXT`): The name of the file.
- `path` (`TEXT`): The full path to the file.
- `last_modified` (`TEXT`): The last modified timestamp of the file, if available.
- `content` (`BLOB`): The file''''''''s content (optional).
- `size` (`INTEGER`): The file size in bytes.
- `content_type` (`TEXT`): The file''''''''s MIME type or inferred content type (e.g., based on the extension).
- `digest` (`TEXT`): The file''''''''s MD5 digest, if available.
- `arg_path` (`TEXT`, hidden): The base path to query files from, specified in the `filter` method.

**Key Features**  
- Supports metadata extraction (e.g., file size, last modified timestamp, MD5 hash).

---

## Example Queries

### Querying Function Documentation
```sql
SELECT * FROM surveilr_function_docs WHERE introduced_in_version = ''''''''1.0.0'''''''';
```'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.5.3'''' as title, ''''# `surveilr` v1.5.3 Release Notes 🎉

---

## 🚀 What''''''''s New

### 1. **Open Project Data Extension**
`surveilr` now includes additional data from Open Project PLM ingestion. Details such as a work package''''''''s versions and relations are now encapsulated in JSON format in a new `elaboration` column within the `ur_ingest_session_plm_acct_project_issue` table. The JSON structure is as follows, with the possibility for extension:
```json
elaboration: {"issue_id": 78829, "relations": [...], "version": {...}}
```

### 2. **Functions for Extension Verification**
Two new functions have been introduced to verify and ensure the presence of certain intended functions and extensions before their use:
- The `select surveilr_ensure_function(''''''''func'''''''', ''''''''if not found msg'''''''', ''''''''func2'''''''', ''''''''if func2 not found msg'''''''')` function can be used to declaratively specify the required function(s), and will produce an error with guidance on how to obtain the function if it is not found.

- The `select surveilr_ensure_extension(''''''''extn.so'''''''', ''''''''../bin/extn2.so'''''''')` function allows for the declarative indication of necessary extensions, and will dynamically load them if they are not already available.'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.5.2'''' as title, ''''# `surveilr` v1.5.2 Release Notes 🎉

---

## 🚀 What''''''''s New

### 1. **`surveilr` SQLite Extensions**
`surveilr` extensions are now statically linked, resolving all extensions and function usage issues. The following extensions are included by default in `surveilr`, with additional ones planned for future releases:
- [`sqlean`](https://github.com/nalgeon/sqlean)
- [`sqlite-url`](https://github.com/asg017/sqlite-url)
- [`sqlite-hashes`](https://github.com/nyurik/sqlite-hashes)
- [`sqlite-lines`](https://github.com/asg017/sqlite-lines)'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.4.3'''' as title, ''''# `surveilr` v1.4.2 Release Notes 🎉

---

## 🚀 What''''''''s New

### 1. Utilizing Custom Extensions with `surveilr`
In the previous release, we introduced the feature of automatically loading extensions from the default `sqlpkg` location. However, this posed a security risk, and we have since disabled that feature. To use extensions installed by `sqlpkg`, simply pass `--sqlpkg`, and the default location will be utilized. If you wish to change the directory from which extensions are loaded, use `--sqlpkg /path/to/extensions`, or specify the directory with the new `SURVEILR_SQLPKG` environment variable.'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.4.2'''' as title, ''''# `surveilr` v1.4.2 Release Notes 🎉

---

## 🚀 What''''''''s New

### 1. Utilizing Custom Extensions with **`surveilr`**
Loading extensions is now straightforward with the `--sqlite-dyn-extn` flag. As long as your extensions are installed via [`sqlpkg`](https://sqlpkg.org/), `surveilr` will automatically detect the default location of `sqlpkg` and all installed extensions. Simply install the extension using `sqlpkg`. To specify a custom path for `sqlpkg`, use the `--sql-pkg-home` argument with a directory containing the extensions, regardless of depth, and `surveilr` will locate them. Additionally, the `SURVEILR_SQLITE_DYN_EXTNS` environment variable has been introduced to designate an extension path instead of using `--sqlite-dyn-extn`.
**Note**: Using `--sqlite-dyn-extn` won''''''''t prevent `surveilr` from loading extensions from `sqlpkg`''''''''s default directory. To disable loading from `sqlpkg`, use the `--no-sqlpkg` flag.

Here''''''''s a detailed example of using `surveilr shell` and `surveilr orchestrate` with dynamic extensions.
**Using `sqlpkg` defaults**
- Download the [`sqlpkg` CLI](https://github.com/nalgeon/sqlpkg-cli?tab=readme-ov-file#download-and-install-preferred-method).
- Download the [text extension](https://sqlpkg.org/?q=text), which offers various text manipulation functions: `sqlpkg install nalgeon/sqlean`
- Run the following command:
  ```bash
  surveilr shell --cmd "select text_substring(''''''''hello world'''''''', 7, 5) AS result" # surveilr loads all extensions from the .sqlpkg default directory
  ```

**Including an additional extension with `sqlpkg`**
Combine `--sqlite-dyn-extn` with `surveilr`''''''''s ability to load extensions from `sqlpkg`
- Add the `path` extension to `sqlpkg`''''''''s installed extensions: `sqlpkg install asg017/path`
- Execute:
  ```bash
  surveilr shell --cmd "SELECT
        text_substring(''''''''hello world'''''''', 7, 5) AS substring_result,
        math_sqrt(9) AS sqrt_result,
        path_parts.type,
        path_parts.part 
    FROM 
        (SELECT * FROM path_parts(''''''''/usr/bin/sqlite3'''''''')) AS path_parts;
    " --sqlite-dyn-extn .extensions/math.so
  ```

**Specify a Custom Directory to Load Extensions From**
A `--sqlpkg-home` flag has been introduced to specify a custom path for extensions. They do not need to be installed by `sqlpkg` to be used. `surveilr` will navigate the specified folder and load all compatible extensions for the operating system—`.so` for Linux, `.dll` for Windows, and `.dylib` for macOS. (If you installed with `sqlpkg`, you don''''''''t need to know the file type).
```bash
surveilr shell --cmd "SELECT text_substring(''''''''hello world'''''''', 7, 5) AS substring_result, math_sqrt(9) AS sqrt_result" --sqlpkg-home ./src/resource_serde/src/functions/extensions/
```

### 2. Upgraded SQLPage
SQLPage has been updated to version 0.31.0, aligning with the latest releases.'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.4.1'''' as title, ''''# `surveilr` v1.4.1 Release Notes 🎉

---

## 🚀 Bug Fixes

### 1. **`surveilr` SQLite Extensions**
To temporarily mitigate the issue with `surveilr` intermittently working due to the dynamic loading of extensions, `surveilr` no longer supports dynamic loading by default. It is now supported only upon request by using the `--sqlite-dyn-extn` flag. This flag is a multiple option that specifies the path to an extension to be loaded into `surveilr`. To obtain the dynamic versions (`.dll`, `.so`, or `.dylib`), you can use [`sqlpkg`](https://sqlpkg.org/) to install the necessary extension.

For instance, to utilize the `text` functions:
- Install the extension with [`sqlpkg`](https://sqlpkg.org/?q=text): `sqlpkg install nalgeon/text`
- Then execute it:
  ```bash
  surveilr shell --cmd "select text_substring(''''''''hello world'''''''', 7, 5);" --sqlite-dyn-extn ./text.so
  ```'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.3.1'''' as title, ''''# `surveilr` v1.3.1 Release Notes 🎉

---

## 🚀 Bug Fixes

### 1. **`surveilr` SQLite Extensions**
This release fixes the `glibc` compatibility error that occured with `surveilr` while registering function extensions.'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.3.0'''' as title, ''''# `surveilr` Release Announcement: Now Fully Compatible Across All Distros 🎉

We are thrilled to announce that `surveilr` is now fully compatible with all major Linux distributions, resolving the longstanding issue related to OpenSSL compatibility! 🚀

## What''''''''s New?
- **Universal Compatibility**: `surveilr` now works seamlessly on **Ubuntu**, **Debian**, **Kali Linux**, and other Linux distributions, across various versions and architectures. Whether you''''''''re using Ubuntu 18.04, Debian 10, or the latest Kali Linux, `surveilr` is ready to perform without any hiccups.
- **Resolved OpenSSL Bug**: We’ve fixed the recurring OpenSSL-related issue that caused headaches for users on older and varied systems. With this update, you no longer need to worry about OpenSSL version mismatches or missing libraries.
'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.2.0'''' as title, ''''# `surveilr` v1.2.0 Release Notes 🎉

## What''''''''s New?
This update introduces two major additions that streamline file system integration and ingestion session management.

---

### New Features

#### 1. `surveilr_ingest_session_id` Scalar Function
The `surveilr_ingest_session_id` function is now available, offering robust management of ingestion sessions. This function ensures efficient session handling by:
- Reusing existing session IDs for devices with active sessions.
- Creating new ingestion sessions when none exist.
- Associating sessions with metadata for improved traceability.


#### 2. `surveilr_udi_dal_fs` Virtual Table Function
The `surveilr_udi_dal_fs` virtual table function provides seamless access to file system resources directly within your SQL queries. With this feature, you can:
- Query file metadata, such as names, paths, sizes, and timestamps.
- Retrieve file content and calculate digests for integrity checks.
- Traverse directories recursively to handle large and nested file systems effortlessly.
'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v2.2.0'''' as title, ''''# `surveilr ` v2.2.0 Release Notes

## 🚀 What''''''''s New

1. JSONL File Ingestion Support

- New Format Support: Added comprehensive JSONL (JSON Lines) file format ingestion capabilities
- Streaming Data Processing: Efficiently handles large streaming JSON datasets line-by-line
- Automatic Schema Detection: Intelligently detects and processes JSONL file structures

## How JSONL Ingestion Works

Unlike regular JSON files that contain a single JSON object or array, JSONL files contain one valid JSON object per
line:

{"id": 1, "name": "Alice", "timestamp": "2025-09-01T10:00:00Z"}
{"id": 2, "name": "Bob", "timestamp": "2025-09-01T10:01:00Z"}
{"id": 3, "name": "Charlie", "timestamp": "2025-09-01T10:02:00Z"}

Ingestion Process:
1. Line-by-Line Reading: File is read sequentially, one line at a time
2. JSON Validation: Each line is validated as proper JSON
3. Individual Processing: Each JSON object is processed as a separate resource
4. Schema Evolution: Supports varying schemas across lines in the same file
6. Line-Specific URIs: Each line gets a unique URI with line number reference for precise tracking

### URI Structure for JSONL:
Each JSON line creates a unique uniform_resource entry with line-specific URI:
/path/to/events.jsonl#L1    # First JSON object
/path/to/events.jsonl#L2    # Second JSON object
/path/to/events.jsonl#L3    # Third JSON object

### Example:
File: /data/user-events.jsonl
Line 1: {"user": "alice", "action": "login", "timestamp": "2025-09-01T10:00:00Z"}
Line 2: {"user": "bob", "action": "logout", "timestamp": "2025-09-01T10:05:00Z"}

### Results in uniform_resource entries with URIs:
/data/user-events.jsonl#L1
/data/user-events.jsonl#L2

This unique URI scheme allows precise tracking of which specific line in the JSONL file each resource originated
from, enabling accurate data lineage and debugging capabilities.'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v2.1.0'''' as title, ''''# `surveilr ` v2.1.0 Release Notes

## 🚀 What''''''''s New

### **1. AI-Powered Natural Language to SQL (ask-ai)**
- New Command: surveilr ask-ai sql converts natural language queries into SQL and executes them against your RSSD
- Smart Context Integration: Automatically retrieves relevant AI context from Surveilr notebook cells for
domain-specific knowledge
- Multiple Output Formats: Support for table, JSON, CSV, and markdown output formats
- Flexible LLM Support: Works with OpenAI-compatible endpoints including local models (Ollama, etc.)

### Basic natural language queries
`surveilr` ask-ai sql "show me all files ingested in the last week"
`surveilr` ask-ai sql "what devices have been scanned?"
`surveilr` ask-ai sql "find all JSON files larger than 1MB"

### Different output formats
`surveilr` ask-ai sql "show device information" --output json
`surveilr` ask-ai sql "list recent sessions" --output csv
`surveilr` ask-ai sql "security audit summary" --output markdown

### Development and debugging
`surveilr` ask-ai sql "show database tables" --show-query
`surveilr` ask-ai sql "count all records" --sql-only

🔧 Configuration

## 🤖 AI Engine Compatibility

The new `ask-ai` feature supports a wide range of AI engines through OpenAI-compatible APIs:

### Supported AI Engines
- **OpenAI**: GPT-4, GPT-3.5-turbo, GPT-4-turbo
- **Local AI Servers**: Ollama, LM Studio, text-generation-webui
- **Cloud Providers**: Azure OpenAI, Anthropic Claude (via compatible proxies)
- **Open Source Models**: Any model served via vLLM, LocalAI, or other OpenAI-compatible servers

### Technical Implementation
Surveilr uses the [ureq HTTP client](https://crates.io/crates/ureq) to communicate with any OpenAI-compatible API
endpoint. For a comprehensive list of supported providers and configuration examples, see the [OpenAI-compatible 
providers documentation](https://docs.litellm.ai/docs/providers/openai_compatible).

### Quick Configuration Examples
```bash
# OpenAI (default)
export SURVEILR_LLM_API_KEY="sk-your-key"

# Ollama (local)
export SURVEILR_LLM_ENDPOINT="http://localhost:11434/v1/chat/completions"

# LM Studio (local)
export SURVEILR_LLM_ENDPOINT="http://localhost:1234/v1/chat/completions"

# Azure OpenAI
export SURVEILR_LLM_ENDPOINT="https://your-resource.openai.azure.com/openai/deployments/your-deployment/chat/completi
ons?api-version=2023-05-15"'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.1.0'''' as title, ''''# `surveilr` v1.1.0 Release Notes 🎉

## 🚀 New Features

### 1. **Integrated Documentation in Web UI**

This release introduces a comprehensive update to the RSSD Web UI, allowing users to access and view all `surveilr`-related SQLite functions, release notes, and internal documentation directly within the interface. This feature enhances user experience by providing integrated, easily navigable documentation without the need to leave the web environment, ensuring that all necessary information is readily available for efficient reference and usage.

### 2. **`uniform_resource` Graph Infrastructure**

The foundational framework for tracking `uniform_resource` content using graph representations has been laid out in this release. This infrastructure allows users to visualize `uniform_resource` data as connected graphs in addition to the traditional relational database structure. To facilitate this, dedicated views—`imap_graph` and `filesystem_graph`—have been created. These views provide a structured way to observe and interact with data from different ingestion sources:

- **`imap_graph`**: Represents the graphical relationships for content ingested through IMAP processes, allowing for a visual mapping of email and folder structures.
- **`filesystem_graph`**: Illustrates file ingestion paths and hierarchies, enabling users to track and manage file-based data more intuitively.

This release marks an important step towards enhancing data tracking capabilities, providing a dual approach of relational and graphical views for better data insights and management.
'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v2.0.0'''' as title, ''''# `surveilr ` v2.0.0 Release Notes

## 🚀 What''''''''s New

### **1. Enhanced Markdown Transformation Workflow**
- Improved mdq Integration: Fixed mdq selector syntax and added comprehensive selector support
- Content Preservation: Markdown transforms no longer null out original content by default 
- Better URI Tracking: Transform results now preserve source file paths (e.g., document.pdf/md-select:headers)

### **2. Dependencies Update**
- Upgraded to SQLPage 0.36.1.'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v3.0.0'''' as title, ''''# Surveilr v3.0.0 - Drizzle ORM Foundation

## Summary

Migrated internal schema generation from SQLa to [Drizzle ORM](https://orm.drizzle.team/) - a lightweight, type-safe TypeScript ORM. This establishes the foundation for optional type-safe database queries while maintaining our **SQL-first philosophy**.

## What Changed

### Schema Generation (Internal)
- **Replaced**: SQLa-based `lifecycle.sql.ts` → Drizzle-generated bootstrap SQL
- **New**: Type-safe schema definitions in `lib/std/drizzle/models.ts` and `views.ts`
- **Result**: Same RSSD structure with enhanced TypeScript support

### Developer Experience
- **Added**: Optional type-safe query helpers for complex scenarios
- **Maintained**: SQL views remain the preferred approach for business logic

## File Organization
```
lib/std/drizzle/
├── models.ts              # RSSD table schemas
├── views.ts              # SQL view definitions
├── bootstrap.sql.ts       # Schema generator
└── drizzle-lifecycle.ts   # Migration cells
```

## Migration Impact

- **End Users**: No changes to `surveilr` CLI commands
- **Developers**: Optional access to type-safe queries when needed
- **Databases**: Same RSSD structure, generated via Drizzle instead of SQLa

## Technical Validation

- ✅ Identical 65+ table structure generated
- ✅ All foreign key constraints preserved
- ✅ File ingestion, transforms, multitenancy functional
- ✅ Web UI and code notebook systems working
- ✅ Complete test suite passing

---'''' as description_md;
          

            SELECT ''''foldable'''' as component;
            SELECT ''''v1.0.0'''' as title, ''''# `surveilr` v1.0.0 Release Notes 🎉

We’re thrilled to announce the release of `surveilr` v1.0, a significant milestone in our journey to deliver powerful tools for continuous security, quality and compliance evidence workflows. This release introduces a streamlined migration system and a seamless, user-friendly experience for accessing the `surveilr` Web UI.

---

## 🚀 New Features

### 1. **Database Migration System**

This release introduces a comprehensive database migration feature that allows smooth and controlled updates to the RSSD structure. Our migration system includes:

- **Structured Notebooks and Cells**: A structured system organizes SQL migration scripts into modular code notebooks, making migration scripts easy to track, audit, and execute as needed.
- **Idempotent vs. Non-Idempotent Handling**: Ensures each migration runs in an optimal and secure manner by tracking cell execution history, allowing for re-execution where safe.
- **Automated State Tracking**: All state changes are logged for complete auditing, showing timestamps, transition details, and the results of each migration step.
- **Transactional Execution**: All migrations run within a single transaction block for seamless rollbacks and data consistency.
- **Dynamic Migration Scripts**: Cells marked for migration are dynamically added to the migration script, reducing manual effort and risk of errors.

This system ensures safe, controlled migration of database changes, enhancing reliability and traceability for every update.

### 2. **Enhanced Default Command and Web UI Launch**

The surveilr executable now starts the Web UI as the default command when no specific CLI commands are passed. This feature aims to enhance accessibility and ease of use for new users and teams. Here’s what happens by default:

- **Automatic Web UI Startup**: By default, running surveilr without additional commands launches the surveilr Web UI.
- **Auto-Browser Launch**: Opens the default browser on the workstation, pointing to the Web UI’s URL and port, providing a user-friendly experience right from the first run.'''' as description_md;
          ''', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'docs/functions.sql', '-- To display title
    SELECT ''text'' AS component, ''Surveilr SQLite Functions'' AS title;

    SELECT ''text'' AS component,
      ''Below is a comprehensive list and description of all Surveilr SQLite functions. Each function includes details about its parameters, return type, and version introduced.''
      AS contents_md;

    SELECT ''list'' AS component, ''Surveilr Functions'' AS title;

    SELECT name AS title,
      NULL AS icon,
      ''functions-inner.sql?function='' || name || ''#function'' AS link,
      $function = name AS active
    FROM surveilr_function_doc
    ORDER BY name;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

INSERT INTO "sqlpage_files" (
              "path", "contents", "last_modified"
            ) VALUES (
              'docs/functions-inner.sql', 'select ''breadcrumb'' as component;
    select ''Home'' as title, ''/'' as link;
    select ''Docs'' as title, ''/docs/index.sql'' as link;
    select ''SQL Functions'' as title, ''/docs/functions.sql'' as link;
    select $function as title, ''/docs/functions-inner.sql?function='' || $function AS link;

    SELECT ''text'' AS component,
      '''' || name || ''()'' AS title, ''function'' AS id
    FROM surveilr_function_doc WHERE name = $function;

    SELECT ''text'' AS component,
      description AS contents_md
    FROM surveilr_function_doc WHERE name = $function;

    SELECT ''text'' AS component,
      ''Introduced in version '' || version || ''.'' AS contents
    FROM surveilr_function_doc WHERE name = $function;

    SELECT ''title'' AS component,
      3 AS level,
      ''Parameters'' AS contents
    WHERE $function IS NOT NULL;

    SELECT ''card'' AS component,
      3 AS columns
      WHERE $function IS NOT NULL;
    SELECT
      json_each.value ->> ''$.name'' AS title,
      json_each.value ->> ''$.description'' AS description,
      json_each.value ->> ''$.data_type'' AS footer,
      ''azure'' AS color
    FROM surveilr_function_doc, json_each(surveilr_function_doc.parameters)
    WHERE name = $function;

    -- Navigation Buttons
    SELECT ''button'' AS component, ''sm'' AS size, ''pill'' AS shape;
    SELECT name AS title,
      NULL AS icon,
      sqlpage.link(''functions-inner.sql'', json_object(''function'', name)) AS link
    FROM surveilr_function_doc
    ORDER BY name;', CURRENT_TIMESTAMP
            ) ON CONFLICT(path) DO UPDATE SET 
              contents = EXCLUDED.contents, 
              last_modified = CURRENT_TIMESTAMP;

-- Console information schema views are now defined in ../../universal/views.ts
-- Views will be created automatically by Drizzle ORM schema introspection
-- This ensures consistency between TypeScript definitions and SQL implementation

-- All console information schema views have been moved to ../../universal/views.ts:
-- - console_information_schema_table
-- - console_information_schema_view
-- - console_content_tabular
-- - console_information_schema_table_col_fkey
-- - console_information_schema_table_col_index
-- - rssd_statistics_overview
-- - rssd_table_statistic;

-- Orchestration views are now defined in ../../universal/views.ts
-- Views will be created automatically by Drizzle ORM schema introspection
-- This ensures consistency between TypeScript definitions and SQL implementation

-- All orchestration views have been moved to ../../universal/views.ts:
-- - orchestration_session_by_device
-- - orchestration_session_duration
-- - orchestration_success_rate
-- - orchestration_session_script
-- - orchestration_executions_by_type
-- - orchestration_execution_success_rate_by_type
-- - orchestration_session_summary
-- - orchestration_issue_remediation
-- - orchestration_logs_by_session;

-- Uniform Resource views are now defined in ../../universal/views.ts
-- Views will be created automatically by Drizzle ORM schema introspection
-- This ensures consistency between TypeScript definitions and SQL implementation

-- All uniform resource views have been moved to ../../universal/views.ts:
-- - uniform_resource_file
-- - uniform_resource_imap
-- - uniform_resource_imap_content  
-- - ur_ingest_session_files_stats
-- - ur_ingest_session_files_stats_latest
-- - ur_ingest_session_tasks_stats
-- - ur_ingest_session_tasks_stats_latest
-- - ur_ingest_session_file_issue;


      -- Auto-generate table and view browser pages using Drizzle pattern
      -- Equivalent to original infoSchemaContentDML() method

      -- Delete existing auto-generated files
      DELETE FROM sqlpage_files WHERE path like 'console/content/table/%.auto.sql';
      DELETE FROM sqlpage_files WHERE path like 'console/content/view/%.auto.sql';

      -- Generate .auto.sql files for each table and view
      INSERT OR REPLACE INTO sqlpage_files (path, contents)
        SELECT
            'console/content/' || tabular_nature || '/' || tabular_name || '.auto.sql',
            'SELECT ''dynamic'' AS component, sqlpage.run_sql(''shell/shell.sql'') AS properties;

              SELECT ''breadcrumb'' AS component;
              SELECT ''Home'' as title, sqlpage.environment_variable(''SQLPAGE_SITE_PREFIX'') || ''/'' AS link;
              SELECT ''Console'' as title, sqlpage.environment_variable(''SQLPAGE_SITE_PREFIX'') || ''/console'' AS link;
              SELECT ''Content'' as title, sqlpage.environment_variable(''SQLPAGE_SITE_PREFIX'') || ''/console/content'' AS link;
              SELECT ''' || tabular_name  || ' ' || tabular_nature || ''' as title, ''#'' AS link;

              SELECT ''title'' AS component, ''' || tabular_name || ' (' || tabular_nature || ') Content'' as contents;

              SET total_rows = (SELECT COUNT(*) FROM ' || tabular_name || ');
              SET limit = COALESCE($limit, 50);
              SET offset = COALESCE($offset, 0);
              SET total_pages = ($total_rows + $limit - 1) / $limit;
              SET current_page = ($offset / $limit) + 1;

              SELECT ''text'' AS component, ''' || info_schema_link_full_md || ''' AS contents_md;
              SELECT ''text'' AS component,
                ''- Start Row: '' || $offset || ''
'' ||
                ''- Rows per Page: '' || $limit || ''
'' ||
                ''- Total Rows: '' || $total_rows || ''
'' ||
                ''- Current Page: '' || $current_page || ''
'' ||
                ''- Total Pages: '' || $total_pages as contents_md
              WHERE $stats IS NOT NULL;

              -- Display table with pagination
              SELECT ''table'' AS component,
                    TRUE AS sort,
                    TRUE AS search,
                    TRUE AS hover,
                    TRUE AS striped_rows,
                    TRUE AS small;
            SELECT * FROM ' || tabular_name || '
            LIMIT $limit
            OFFSET $offset;

            SELECT ''text'' AS component,
                (SELECT CASE WHEN $current_page > 1 THEN ''[Previous](?limit='' || $limit || ''&offset='' || ($offset - $limit) || '')'' ELSE '''' END) || '' '' ||
                ''(Page '' || $current_page || '' of '' || $total_pages || '') '' ||
                (SELECT CASE WHEN $current_page < $total_pages THEN ''[Next](?limit='' || $limit || ''&offset='' || ($offset + $limit) || '')'' ELSE '''' END)
                AS contents_md;'
        FROM console_content_tabular;

      -- Generate redirect files (non-auto) that point to auto-generated ones
      INSERT OR IGNORE INTO sqlpage_files (path, contents)
        SELECT
            'console/content/' || tabular_nature || '/' || tabular_name || '.sql',
            'SELECT ''redirect'' AS component, sqlpage.environment_variable(''SQLPAGE_SITE_PREFIX'') || ''/console/content/' || tabular_nature || '/' || tabular_name || '.auto.sql'' AS link WHERE $stats IS NULL;' || char(10) ||
            'SELECT ''redirect'' AS component, sqlpage.environment_variable(''SQLPAGE_SITE_PREFIX'') || ''/console/content/' || tabular_nature || '/' || tabular_name || '.auto.sql?stats='' || $stats AS link WHERE $stats IS NOT NULL;'
        FROM console_content_tabular;
