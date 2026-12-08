export type DuplicateAction = "Keep" | "Skip";

export interface SyntheticAccount {
  id: string;
  name: string;
  currencyCode: string;
  currencyExponent: number;
}

export interface ColumnMapping {
  date: number | null;
  description: number | null;
  amount: number | null;
}

export interface PreviewRow {
  id: string;
  rowNumber: number;
  cells: string[];
  issues: string[];
}

export interface FilePreview {
  id: string;
  name: string;
  headers: string[];
  sheetName: string | null;
  mapping: ColumnMapping;
  rows: PreviewRow[];
  rowCount: number;
  errors: string[];
}

export interface DuplicateCandidate {
  id: string;
  fileNames: [string, string];
  rowNumbers: [number, number];
  rowIds: [string, string];
}

export interface ImportPreview {
  accountId: string;
  accountName: string;
  files: FilePreview[];
  candidates: DuplicateCandidate[];
  rowCount: number;
}

export interface DuplicateDecision {
  candidateId: string;
  action: DuplicateAction;
}

export interface SaveResult {
  accountId: string;
  fileCount: number;
  rowCount: number;
  keptDuplicates: number;
  skippedDuplicates: number;
}

export interface StatementFile {
  name: string;
  bytes: number[];
}
