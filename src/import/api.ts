import { invoke } from "@tauri-apps/api/core";
import type {
  ColumnMapping,
  DuplicateDecision,
  ImportPreview,
  SaveResult,
  StatementFile,
  SyntheticAccount,
} from "./types";

export async function listSyntheticAccounts(): Promise<SyntheticAccount[]> {
  return invoke<SyntheticAccount[]>("list_synthetic_accounts");
}

export async function prepareStatementBatch(
  accountId: string,
  files: StatementFile[],
): Promise<ImportPreview> {
  return invoke<ImportPreview>("parse_statement_batch", { accountId, files });
}

export async function updateStatementMapping(
  fileId: string,
  mapping: ColumnMapping,
): Promise<ImportPreview> {
  return invoke<ImportPreview>("update_statement_mapping", {
    update: { fileId, mapping },
  });
}

export async function saveStatementBatch(
  decisions: DuplicateDecision[],
): Promise<SaveResult> {
  return invoke<SaveResult>("save_staged_batch", { decisions });
}

export async function cancelStatementBatch(): Promise<void> {
  return invoke<void>("cancel_staged_batch");
}
