//! Bounded, session-only CSV and XLSX statement review.
use calamine::{DataRef, Reader, Xlsx};
use csv::ReaderBuilder;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::io::Cursor;
use std::path::Path;
use std::sync::Mutex;
use zip::ZipArchive;

const MAX_FILE_BYTES: usize = 20 * 1024 * 1024;
const MAX_BATCH_BYTES: usize = 50 * 1024 * 1024;
const MAX_COLUMNS: usize = 64;
const MAX_ROWS: usize = 100_000;
const MAX_EXPANDED_BYTES: usize = 50 * 1024 * 1024;
const MAX_XLSX_ENTRIES: usize = 1_000;
const PREVIEW_ROWS: usize = 50;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StatementFile {
    name: String,
    bytes: Vec<u8>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ColumnMapping {
    date: Option<usize>,
    description: Option<usize>,
    amount: Option<usize>,
}

impl ColumnMapping {
    fn detect(headers: &[String]) -> Self {
        Self {
            date: find_header(headers, &["date", "transaction date", "posted date"]),
            description: find_header(
                headers,
                &["description", "details", "payee", "merchant", "memo"],
            ),
            amount: find_header(headers, &["amount", "transaction amount", "value"]),
        }
    }

    fn is_complete(&self) -> bool {
        let selected = [self.date, self.description, self.amount];
        selected.iter().all(Option::is_some)
            && selected.into_iter().flatten().collect::<HashSet<_>>().len() == 3
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MappingUpdate {
    file_id: String,
    mapping: ColumnMapping,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub(crate) enum DuplicateAction {
    #[serde(rename = "Keep")]
    Keep,
    #[serde(rename = "Skip")]
    Skip,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DuplicateDecision {
    candidate_id: String,
    action: DuplicateAction,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PreviewRow {
    id: String,
    row_number: usize,
    cells: Vec<String>,
    issues: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FilePreview {
    id: String,
    name: String,
    headers: Vec<String>,
    sheet_name: Option<String>,
    mapping: ColumnMapping,
    rows: Vec<PreviewRow>,
    row_count: usize,
    errors: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DuplicateCandidate {
    id: String,
    file_names: [String; 2],
    row_numbers: [usize; 2],
    row_ids: [String; 2],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ImportPreview {
    account_id: String,
    account_name: String,
    files: Vec<FilePreview>,
    candidates: Vec<DuplicateCandidate>,
    row_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SaveResult {
    account_id: String,
    file_count: usize,
    row_count: usize,
    kept_duplicates: usize,
    skipped_duplicates: usize,
}

#[derive(Clone, Debug)]
struct ParsedFile {
    rows: Vec<ParsedRow>,
    headers: Vec<String>,
    sheet_name: Option<String>,
    mapping: ColumnMapping,
    expanded_bytes: usize,
}

#[derive(Clone, Debug)]
struct ParsedRow {
    source_row_number: usize,
    cells: Vec<String>,
}

#[derive(Clone, Debug)]
struct DraftFile {
    id: String,
    name: String,
    #[allow(dead_code)]
    source: Vec<u8>,
    parsed: Option<ParsedFile>,
    error: Option<String>,
}

#[derive(Clone, Debug)]
struct DraftBatch {
    account_id: String,
    account_name: String,
    files: Vec<DraftFile>,
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
struct SavedBatch {
    batch: DraftBatch,
    duplicate_decisions: Vec<DuplicateDecision>,
}

#[derive(Default)]
struct SessionData {
    draft: Option<DraftBatch>,
    saved: Option<SavedBatch>,
}

/// Managed Tauri state containing only live-session statement bytes and parsed rows.
#[derive(Default)]
pub(crate) struct ImportSession {
    data: Mutex<SessionData>,
}

impl ImportSession {
    pub(crate) fn parse(
        &self,
        account_id: String,
        files: Vec<StatementFile>,
    ) -> Result<ImportPreview, String> {
        validate_sources(&files)?;
        let accounts = crate::synthetic_accounts::available()
            .map_err(|_| "Synthetic account list unavailable.".to_string())?;
        let account = accounts
            .iter()
            .find(|account| account.id == account_id)
            .ok_or_else(|| "Select an available synthetic account.".to_string())?;
        let mut parsed_files = Vec::with_capacity(files.len());
        let mut remaining_expanded_bytes = MAX_EXPANDED_BYTES;

        for (index, file) in files.into_iter().enumerate() {
            let name = safe_file_name(&file.name);
            let id = format!("source-{index}");
            let parsed = parse_file(&name, &file.bytes, remaining_expanded_bytes);
            match parsed {
                Ok(parsed) => {
                    remaining_expanded_bytes = remaining_expanded_bytes
                        .checked_sub(parsed.expanded_bytes)
                        .unwrap_or(0);
                    parsed_files.push(DraftFile {
                        id,
                        name,
                        source: file.bytes,
                        parsed: Some(parsed),
                        error: None,
                    });
                }
                Err(error) => parsed_files.push(DraftFile {
                    id,
                    name,
                    source: file.bytes,
                    parsed: None,
                    error: Some(error),
                }),
            }
        }

        let draft = DraftBatch {
            account_id,
            account_name: account.name.clone(),
            files: parsed_files,
        };
        let preview = build_preview(&draft);
        let mut data = self
            .data
            .lock()
            .map_err(|_| "Statement review state unavailable.".to_string())?;
        data.draft = Some(draft);
        Ok(preview)
    }

    pub(crate) fn update_mapping(&self, update: MappingUpdate) -> Result<ImportPreview, String> {
        let mut data = self
            .data
            .lock()
            .map_err(|_| "Statement review state unavailable.".to_string())?;
        let draft = data
            .draft
            .as_mut()
            .ok_or_else(|| "No statement batch is being reviewed.".to_string())?;
        let file = draft
            .files
            .iter_mut()
            .find(|file| file.id == update.file_id)
            .ok_or_else(|| "The selected statement is no longer in review.".to_string())?;
        let parsed = file.parsed.as_mut().ok_or_else(|| {
            "This statement must be repaired before its mapping can change.".to_string()
        })?;
        validate_mapping_indices(parsed.headers.len(), &update.mapping)?;
        parsed.mapping = update.mapping;
        Ok(build_preview(draft))
    }

    pub(crate) fn save(&self, decisions: Vec<DuplicateDecision>) -> Result<SaveResult, String> {
        let mut data = self
            .data
            .lock()
            .map_err(|_| "Statement review state unavailable.".to_string())?;
        let draft = data
            .draft
            .as_ref()
            .ok_or_else(|| "No statement batch is ready to save.".to_string())?;
        validate_batch(draft)?;
        let preview = build_preview(draft);
        let action_counts = validate_decisions(&preview.candidates, &decisions)?;
        let result = SaveResult {
            account_id: draft.account_id.clone(),
            file_count: draft.files.len(),
            row_count: preview.row_count,
            kept_duplicates: action_counts.0,
            skipped_duplicates: action_counts.1,
        };

        data.saved = Some(SavedBatch {
            batch: draft.clone(),
            duplicate_decisions: decisions,
        });
        Ok(result)
    }

    pub(crate) fn cancel(&self) -> Result<(), String> {
        let mut data = self
            .data
            .lock()
            .map_err(|_| "Statement review state unavailable.".to_string())?;
        data.draft = None;
        data.saved = None;
        Ok(())
    }
}

fn validate_sources(files: &[StatementFile]) -> Result<(), String> {
    if files.is_empty() {
        return Err("Choose at least one statement file.".to_string());
    }
    let mut total = 0_usize;
    for file in files {
        if file.bytes.is_empty() {
            return Err("Selected statement files cannot be empty.".to_string());
        }
        if file.bytes.len() > MAX_FILE_BYTES {
            return Err("Each statement file must be 20 MiB or smaller.".to_string());
        }
        total = total
            .checked_add(file.bytes.len())
            .ok_or_else(|| "The selected batch is too large.".to_string())?;
    }
    if total > MAX_BATCH_BYTES {
        return Err("The selected batch must be 50 MiB or smaller.".to_string());
    }
    Ok(())
}

fn safe_file_name(input: &str) -> String {
    let file_name = Path::new(input)
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("statement");
    let sanitized: String = file_name
        .chars()
        .filter(|character| !character.is_control())
        .take(120)
        .collect();
    if sanitized.is_empty() {
        "statement".to_string()
    } else {
        sanitized
    }
}

fn parse_file(
    file_name: &str,
    bytes: &[u8],
    remaining_expanded_bytes: usize,
) -> Result<ParsedFile, String> {
    let extension = Path::new(file_name)
        .extension()
        .and_then(|value| value.to_str())
        .map(str::to_ascii_lowercase);
    match extension.as_deref() {
        Some("csv") => parse_csv(bytes, remaining_expanded_bytes),
        Some("xlsx") => parse_xlsx(bytes, remaining_expanded_bytes),
        _ => Err("Unsupported file type. Choose a CSV or XLSX file.".to_string()),
    }
}

fn parse_csv(bytes: &[u8], remaining_expanded_bytes: usize) -> Result<ParsedFile, String> {
    if has_blank_csv_record(bytes) {
        return Err("Remove blank CSV records so row numbers remain accurate.".to_string());
    }
    if bytes.len() > remaining_expanded_bytes {
        return Err("The batch exceeds the 50 MiB expanded import limit.".to_string());
    }
    let mut reader = ReaderBuilder::new()
        .has_headers(true)
        .trim(csv::Trim::All)
        .flexible(false)
        .from_reader(bytes);
    let headers = reader
        .headers()
        .map_err(|_| "CSV headers could not be read.".to_string())?
        .iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    validate_headers(&headers)?;
    let mut rows = Vec::new();
    for result in reader.records() {
        let record = result.map_err(|_| {
            format!(
                "CSV row {} is malformed. Check the statement and choose it again.",
                rows.len() + 2
            )
        })?;
        if record.len() != headers.len() {
            return Err(format!(
                "CSV row {} has a different column count.",
                rows.len() + 2
            ));
        }
        if rows.len() == MAX_ROWS {
            return Err("A statement cannot contain more than 100,000 rows.".to_string());
        }
        let source_row_number = record
            .position()
            .map(|position| position.line() as usize)
            .unwrap_or(rows.len() + 2);
        rows.push(ParsedRow {
            source_row_number,
            cells: record.iter().map(str::to_string).collect(),
        });
    }
    if rows.is_empty() {
        return Err("The statement contains headers but no data rows.".to_string());
    }
    let mapping = ColumnMapping::detect(&headers);
    Ok(ParsedFile {
        rows,
        headers,
        sheet_name: None,
        mapping,
        expanded_bytes: bytes.len(),
    })
}

fn has_blank_csv_record(bytes: &[u8]) -> bool {
    let mut in_quotes = false;
    let mut line_has_data = false;
    let mut index = 0;
    while index < bytes.len() {
        let value = bytes[index];
        match value {
            b'"' => {
                line_has_data = true;
                if in_quotes && bytes.get(index + 1) == Some(&b'"') {
                    index += 1;
                } else {
                    in_quotes = !in_quotes;
                }
            }
            b'\r' if !in_quotes => {
                if bytes.get(index + 1) == Some(&b'\n') {
                    index += 1;
                }
                if !line_has_data {
                    return true;
                }
                line_has_data = false;
            }
            b'\n' if !in_quotes => {
                if !line_has_data {
                    return true;
                }
                line_has_data = false;
            }
            b' ' | b'\t' if !in_quotes => {}
            _ => line_has_data = true,
        }
        index += 1;
    }
    false
}

fn parse_xlsx(bytes: &[u8], remaining_expanded_bytes: usize) -> Result<ParsedFile, String> {
    let archive_expanded_bytes = validate_xlsx_archive(bytes)?;
    if archive_expanded_bytes > remaining_expanded_bytes {
        return Err("The batch exceeds the 50 MiB expanded import limit.".to_string());
    }
    let cell_text_budget = remaining_expanded_bytes - archive_expanded_bytes;
    let mut workbook = Xlsx::new(Cursor::new(bytes))
        .map_err(|_| "XLSX contents could not be read.".to_string())?;
    let sheet_name = workbook
        .sheet_names()
        .first()
        .cloned()
        .ok_or_else(|| "The XLSX file contains no worksheets.".to_string())?;
    let mut cells = workbook
        .worksheet_cells_reader(&sheet_name)
        .map_err(|_| "The first XLSX worksheet could not be read.".to_string())?;
    let dimensions = cells.dimensions();
    let dimension_rows = dimensions
        .end
        .0
        .saturating_sub(dimensions.start.0)
        .saturating_add(1);
    let dimension_columns = dimensions
        .end
        .1
        .saturating_sub(dimensions.start.1)
        .saturating_add(1);
    if dimension_rows as usize > MAX_ROWS + 1 {
        return Err("A statement cannot contain more than 100,000 rows.".to_string());
    }
    if dimension_columns as usize > MAX_COLUMNS {
        return Err("A statement cannot contain more than 64 columns.".to_string());
    }

    let mut headers: Option<Vec<String>> = None;
    let mut data_rows = Vec::new();
    let mut current_row_index = None;
    let mut current_row = Vec::new();
    let mut expanded_text_bytes = 0_usize;
    let mut first_column = None;

    while let Some(cell) = cells
        .next_cell()
        .map_err(|_| "The first XLSX worksheet could not be read.".to_string())?
    {
        let (row_index, column_index) = cell.get_position();
        if current_row_index.is_some_and(|current| current != row_index) {
            finish_xlsx_row(
                &mut headers,
                &mut data_rows,
                std::mem::take(&mut current_row),
                current_row_index.map(|row| row as usize + 1),
            )?;
        }
        current_row_index = Some(row_index);
        first_column.get_or_insert(column_index);
        let relative_column = column_index
            .checked_sub(first_column.expect("first column"))
            .ok_or_else(|| "The XLSX worksheet has columns before its header.".to_string())?;
        if relative_column as usize >= MAX_COLUMNS {
            return Err("A statement cannot contain more than 64 columns.".to_string());
        }
        if current_row.len() <= relative_column as usize {
            current_row.resize(relative_column as usize + 1, String::new());
        }
        let text = data_ref_text(cell.get_value());
        expanded_text_bytes = expanded_text_bytes
            .checked_add(text.len())
            .ok_or_else(|| "The XLSX worksheet expands beyond the safe text limit.".to_string())?;
        if expanded_text_bytes > cell_text_budget {
            return Err("The batch exceeds the 50 MiB expanded import limit.".to_string());
        }
        current_row[relative_column as usize] = text;
    }
    finish_xlsx_row(
        &mut headers,
        &mut data_rows,
        current_row,
        current_row_index.map(|row| row as usize + 1),
    )?;
    let headers = headers.ok_or_else(|| "The first XLSX worksheet is empty.".to_string())?;
    validate_headers(&headers)?;
    if data_rows.is_empty() {
        return Err("The worksheet contains headers but no data rows.".to_string());
    }
    let mapping = ColumnMapping::detect(&headers);
    Ok(ParsedFile {
        rows: data_rows,
        headers,
        sheet_name: Some(sheet_name),
        mapping,
        expanded_bytes: archive_expanded_bytes + expanded_text_bytes,
    })
}

fn finish_xlsx_row(
    headers: &mut Option<Vec<String>>,
    rows: &mut Vec<ParsedRow>,
    row: Vec<String>,
    source_row_number: Option<usize>,
) -> Result<(), String> {
    if row.is_empty() {
        return Ok(());
    }
    if headers.is_none() {
        *headers = Some(row);
        return Ok(());
    }
    if rows.len() == MAX_ROWS {
        return Err("A statement cannot contain more than 100,000 rows.".to_string());
    }
    let mut row = row;
    let header_count = headers.as_ref().expect("headers").len();
    if row.len() > header_count && row[header_count..].iter().any(|cell| !cell.is_empty()) {
        return Err("An XLSX data row contains more columns than its header.".to_string());
    }
    row.resize(header_count, String::new());
    row.truncate(header_count);
    rows.push(ParsedRow {
        source_row_number: source_row_number.unwrap_or(rows.len() + 2),
        cells: row,
    });
    Ok(())
}

fn validate_xlsx_archive(bytes: &[u8]) -> Result<usize, String> {
    let mut archive = ZipArchive::new(Cursor::new(bytes))
        .map_err(|_| "XLSX archive contents could not be inspected.".to_string())?;
    if archive.len() > MAX_XLSX_ENTRIES {
        return Err("The XLSX file contains too many archive entries.".to_string());
    }
    let mut sizes = Vec::with_capacity(archive.len());
    for index in 0..archive.len() {
        let entry = archive
            .by_index(index)
            .map_err(|_| "XLSX archive contents could not be inspected.".to_string())?;
        sizes.push(entry.size());
    }
    let total = validate_xlsx_expansion_sizes(&sizes)?;
    Ok(total as usize)
}

fn validate_xlsx_expansion_sizes(sizes: &[u64]) -> Result<u64, String> {
    let mut total = 0_u64;
    for size in sizes {
        if *size > MAX_EXPANDED_BYTES as u64 {
            return Err("An XLSX archive entry expands beyond the 50 MiB limit.".to_string());
        }
        total = total
            .checked_add(*size)
            .ok_or_else(|| "The XLSX archive is too large after expansion.".to_string())?;
        if total > MAX_EXPANDED_BYTES as u64 {
            return Err("The XLSX archive expands beyond the 50 MiB total limit.".to_string());
        }
    }
    Ok(total)
}

fn data_ref_text(value: &DataRef<'_>) -> String {
    match value {
        DataRef::Empty => String::new(),
        DataRef::Int(value) => value.to_string(),
        DataRef::Float(value) => value.to_string(),
        DataRef::String(value) => value.clone(),
        DataRef::SharedString(value) => (*value).to_string(),
        DataRef::Bool(value) => value.to_string(),
        DataRef::DateTime(value) => value.to_string(),
        DataRef::DateTimeIso(value) | DataRef::DurationIso(value) => value.clone(),
        DataRef::Error(_) => "#ERROR".to_string(),
    }
}

fn validate_headers(headers: &[String]) -> Result<(), String> {
    if headers.is_empty() {
        return Err("The statement has no column headers.".to_string());
    }
    if headers.len() > MAX_COLUMNS {
        return Err("A statement cannot contain more than 64 columns.".to_string());
    }
    if headers.iter().all(|header| header.trim().is_empty()) {
        return Err("The statement has no readable column headers.".to_string());
    }
    Ok(())
}

fn find_header(headers: &[String], aliases: &[&str]) -> Option<usize> {
    headers
        .iter()
        .position(|header| aliases.contains(&normalize_header(header).as_str()))
}

fn normalize_header(header: &str) -> String {
    header
        .trim()
        .to_ascii_lowercase()
        .replace(['_', '-'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn build_preview(batch: &DraftBatch) -> ImportPreview {
    let files =
        batch
            .files
            .iter()
            .map(|file| {
                let Some(parsed) = &file.parsed else {
                    return FilePreview {
                        id: file.id.clone(),
                        name: file.name.clone(),
                        headers: Vec::new(),
                        sheet_name: None,
                        mapping: ColumnMapping {
                            date: None,
                            description: None,
                            amount: None,
                        },
                        rows: Vec::new(),
                        row_count: 0,
                        errors: vec![file.error.clone().unwrap_or_else(|| {
                            "Statement contents could not be parsed.".to_string()
                        })],
                    };
                };
                let mut errors = Vec::new();
                if !parsed.mapping.is_complete() {
                    errors.push("Map date, description, and amount before saving.".to_string());
                } else if parsed
                    .rows
                    .iter()
                    .any(|row| !row_issues(&row.cells, &parsed.mapping).is_empty())
                {
                    errors.push(
                        "One or more mapped rows are incomplete. Check the source and try again."
                            .to_string(),
                    );
                }
                let rows = parsed
                    .rows
                    .iter()
                    .take(PREVIEW_ROWS)
                    .map(|row| PreviewRow {
                        id: format!("{}:{}", file.id, row.source_row_number),
                        row_number: row.source_row_number,
                        cells: row.cells.clone(),
                        issues: row_issues(&row.cells, &parsed.mapping),
                    })
                    .collect::<Vec<_>>();
                FilePreview {
                    id: file.id.clone(),
                    name: file.name.clone(),
                    headers: parsed.headers.clone(),
                    sheet_name: parsed.sheet_name.clone(),
                    mapping: parsed.mapping.clone(),
                    rows,
                    row_count: parsed.rows.len(),
                    errors,
                }
            })
            .collect::<Vec<_>>();
    let row_count = batch
        .files
        .iter()
        .filter_map(|file| file.parsed.as_ref())
        .map(|parsed| parsed.rows.len())
        .sum();
    let candidates = duplicate_candidates(batch);
    ImportPreview {
        account_id: batch.account_id.clone(),
        account_name: batch.account_name.clone(),
        files,
        candidates,
        row_count,
    }
}

fn row_issues(cells: &[String], mapping: &ColumnMapping) -> Vec<String> {
    let mut issues = Vec::new();
    for (label, index) in [
        ("date", mapping.date),
        ("description", mapping.description),
        ("amount", mapping.amount),
    ] {
        let Some(index) = index else {
            issues.push(format!("Map a {label} column."));
            continue;
        };
        if cells.get(index).is_none_or(|value| value.trim().is_empty()) {
            issues.push(format!("Missing mapped {label}."));
        }
    }
    issues
}

fn duplicate_candidates(batch: &DraftBatch) -> Vec<DuplicateCandidate> {
    let mut seen: HashMap<(String, String, String), (String, String, usize)> = HashMap::new();
    let mut candidates = Vec::new();
    for file in &batch.files {
        let Some(parsed) = &file.parsed else {
            continue;
        };
        if !parsed.mapping.is_complete() {
            continue;
        }
        for row in &parsed.rows {
            let Some(key) = mapped_key(&row.cells, &parsed.mapping) else {
                continue;
            };
            let row_number = row.source_row_number;
            let row_id = format!("{}:{row_number}", file.id);
            if let Some((first_file_name, first_row_id, first_row_number)) = seen.get(&key) {
                let candidate_number = candidates.len() + 1;
                candidates.push(DuplicateCandidate {
                    id: format!("candidate-{candidate_number}"),
                    file_names: [first_file_name.clone(), file.name.clone()],
                    row_numbers: [*first_row_number, row_number],
                    row_ids: [first_row_id.clone(), row_id],
                });
            } else {
                seen.insert(key, (file.name.clone(), row_id, row_number));
            }
        }
    }
    candidates
}

fn mapped_key(cells: &[String], mapping: &ColumnMapping) -> Option<(String, String, String)> {
    let cell = |index: Option<usize>| {
        index
            .and_then(|index| cells.get(index))
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
    };
    Some((
        cell(mapping.date)?,
        cell(mapping.description)?.to_ascii_lowercase(),
        cell(mapping.amount)?,
    ))
}

fn validate_mapping_indices(header_count: usize, mapping: &ColumnMapping) -> Result<(), String> {
    for index in [mapping.date, mapping.description, mapping.amount]
        .into_iter()
        .flatten()
    {
        if index >= header_count {
            return Err("A mapped column is no longer available.".to_string());
        }
    }
    let selected = [mapping.date, mapping.description, mapping.amount]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
    if selected.len() != selected.iter().collect::<HashSet<_>>().len() {
        return Err("Map date, description, and amount to different columns.".to_string());
    }
    Ok(())
}

fn validate_batch(batch: &DraftBatch) -> Result<(), String> {
    for file in &batch.files {
        if file.error.is_some() {
            return Err("Resolve parser errors before saving the staged batch.".to_string());
        }
        let parsed = file
            .parsed
            .as_ref()
            .ok_or_else(|| "Resolve parser errors before saving the staged batch.".to_string())?;
        if !parsed.mapping.is_complete() {
            return Err("Map date, description, and amount for every file.".to_string());
        }
        validate_mapping_indices(parsed.headers.len(), &parsed.mapping)?;
        if parsed
            .rows
            .iter()
            .any(|row| !row_issues(&row.cells, &parsed.mapping).is_empty())
        {
            return Err(
                "Resolve all mapped-row errors before saving the staged batch.".to_string(),
            );
        }
    }
    Ok(())
}

fn validate_decisions(
    candidates: &[DuplicateCandidate],
    decisions: &[DuplicateDecision],
) -> Result<(usize, usize), String> {
    let candidate_ids = candidates
        .iter()
        .map(|candidate| candidate.id.as_str())
        .collect::<HashSet<_>>();
    let mut unique = HashMap::new();
    for decision in decisions {
        if !candidate_ids.contains(decision.candidate_id.as_str()) {
            return Err("The duplicate decisions no longer match this review.".to_string());
        }
        if unique
            .insert(decision.candidate_id.clone(), decision.action.clone())
            .is_some()
        {
            return Err("Review each duplicate candidate once.".to_string());
        }
    }
    if unique.len() != candidates.len() {
        return Err("Review every duplicate candidate as Keep or Skip before saving.".to_string());
    }
    let skipped = unique
        .values()
        .filter(|action| matches!(action, DuplicateAction::Skip))
        .count();
    Ok((unique.len() - skipped, skipped))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn csv_file(name: &str, contents: &str) -> StatementFile {
        StatementFile {
            name: name.to_string(),
            bytes: contents.as_bytes().to_vec(),
        }
    }

    #[test]
    fn parses_csv_maps_columns_and_marks_equal_rows_for_review() {
        let session = ImportSession::default();
        let preview = session
            .parse(
                "synthetic-checking".to_string(),
                vec![csv_file(
                    "statement.csv",
                    "Date,Description,Amount\n2026-12-01,Synthetic coffee,-4.25\n2026-12-01,Synthetic coffee,-4.25\n",
                )],
            )
            .expect("parse CSV");

        assert_eq!(preview.row_count, 2);
        assert_eq!(preview.files[0].mapping.date, Some(0));
        assert_eq!(preview.candidates.len(), 1);
        assert!(preview.files[0].errors.is_empty());
    }

    #[test]
    fn rejects_blank_csv_records_to_preserve_row_numbers() {
        let session = ImportSession::default();
        let preview = session
            .parse(
                "synthetic-checking".to_string(),
                vec![csv_file(
                    "statement.csv",
                    "Date,Description,Amount\n\n2026-12-02,Synthetic food,-5.00\n",
                )],
            )
            .expect("parse CSV with blank line");

        assert!(preview.files[0].errors[0].contains("blank CSV records"));
        assert!(preview.files[0].rows.is_empty());
    }

    #[test]
    fn parser_errors_keep_the_source_in_the_live_session() {
        let session = ImportSession::default();
        let preview = session
            .parse(
                "synthetic-checking".to_string(),
                vec![csv_file(
                    "broken.csv",
                    "Date,Description,Amount\n2026-12-01,Missing amount\n",
                )],
            )
            .expect("return a recoverable preview");

        assert_eq!(preview.files[0].errors.len(), 1);
        let data = session.data.lock().expect("session state");
        assert_eq!(
            data.draft.as_ref().expect("draft").files[0].source.len(),
            b"Date,Description,Amount\n2026-12-01,Missing amount\n".len()
        );
    }

    #[test]
    fn parses_embedded_synthetic_xlsx_fixture() {
        let bytes = decode_base64(
            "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",
        );
        let session = ImportSession::default();
        let preview = session
            .parse(
                "synthetic-credit-card".to_string(),
                vec![StatementFile {
                    name: "statement.xlsx".to_string(),
                    bytes,
                }],
            )
            .expect("parse XLSX");

        assert_eq!(preview.row_count, 1);
        assert_eq!(preview.files[0].sheet_name.as_deref(), Some("Statements"));
        assert_eq!(preview.files[0].mapping.date, Some(0));
        assert!(preview.files[0].errors.is_empty());
    }

    #[test]
    fn rejects_oversized_xlsx_expansion_before_parsing() {
        assert!(validate_xlsx_expansion_sizes(&[MAX_EXPANDED_BYTES as u64 + 1]).is_err());
        assert!(
            validate_xlsx_expansion_sizes(&[
                (MAX_EXPANDED_BYTES / 2) as u64,
                (MAX_EXPANDED_BYTES / 2) as u64 + 1,
            ])
            .is_err()
        );
    }

    #[test]
    fn preserves_physical_xlsx_row_numbers() {
        let mut headers = Some(vec!["Date".to_string()]);
        let mut rows = Vec::new();
        finish_xlsx_row(
            &mut headers,
            &mut rows,
            vec!["2026-12-08".to_string()],
            Some(8),
        )
        .expect("finish XLSX row");

        assert_eq!(rows[0].source_row_number, 8);
    }

    #[test]
    fn save_requires_duplicate_decisions_and_preserves_the_previous_saved_batch_on_error() {
        let session = ImportSession::default();
        session
            .parse(
                "synthetic-checking".to_string(),
                vec![csv_file(
                    "first.csv",
                    "Date,Description,Amount\n2026-12-01,Synthetic coffee,-4.25\n",
                )],
            )
            .expect("parse first");
        session.save(Vec::new()).expect("save without candidates");

        let preview = session
            .parse(
                "synthetic-checking".to_string(),
                vec![csv_file(
                    "second.csv",
                    "Date,Description,Amount\n2026-12-02,Synthetic food,-5.00\n2026-12-02,Synthetic food,-5.00\n",
                )],
            )
            .expect("parse second");
        assert!(session.save(Vec::new()).is_err());
        let result = session
            .save(vec![DuplicateDecision {
                candidate_id: preview.candidates[0].id.clone(),
                action: DuplicateAction::Skip,
            }])
            .expect("save after review");
        assert_eq!(result.kept_duplicates, 0);
        assert_eq!(result.skipped_duplicates, 1);

        session
            .parse(
                "synthetic-checking".to_string(),
                vec![csv_file(
                    "third.csv",
                    "Date,Description,Amount\n,Missing date,-1.00\n",
                )],
            )
            .expect("parse invalid row");
        assert!(session.save(Vec::new()).is_err());
        let data = session.data.lock().expect("session state");
        let saved = data.saved.as_ref().expect("previous saved batch");
        assert_eq!(saved.batch.files[0].name, "second.csv");
        assert_eq!(
            saved.duplicate_decisions,
            vec![DuplicateDecision {
                candidate_id: preview.candidates[0].id.clone(),
                action: DuplicateAction::Skip,
            }]
        );
    }

    #[test]
    fn mapping_changes_are_validated_before_save() {
        let session = ImportSession::default();
        let preview = session
            .parse(
                "synthetic-checking".to_string(),
                vec![csv_file(
                    "statement.csv",
                    "When,Payee,Value\n2026-12-01,Synthetic coffee,-4.25\n",
                )],
            )
            .expect("parse");
        assert!(!preview.files[0].mapping.is_complete());

        let updated = session
            .update_mapping(MappingUpdate {
                file_id: preview.files[0].id.clone(),
                mapping: ColumnMapping {
                    date: Some(0),
                    description: Some(1),
                    amount: Some(2),
                },
            })
            .expect("update mapping");
        assert!(updated.files[0].errors.is_empty());
    }

    #[test]
    fn rejects_reused_mapping_columns() {
        let session = ImportSession::default();
        let preview = session
            .parse(
                "synthetic-checking".to_string(),
                vec![csv_file(
                    "statement.csv",
                    "Date,Description,Amount\n2026-12-01,Synthetic coffee,-4.25\n",
                )],
            )
            .expect("parse");

        let result = session.update_mapping(MappingUpdate {
            file_id: preview.files[0].id.clone(),
            mapping: ColumnMapping {
                date: Some(0),
                description: Some(0),
                amount: Some(2),
            },
        });
        assert!(result.is_err());
    }

    #[test]
    fn aggregate_expansion_budget_prevents_later_xlsx_parse() {
        let bytes = decode_base64(
            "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",
        );

        let result = parse_file("statement.xlsx", &bytes, 0);
        assert!(result.is_err());
    }

    #[test]
    fn duplicate_action_matches_tauri_json_casing() {
        let decision: DuplicateDecision =
            serde_json::from_str(r#"{"candidateId":"candidate-1","action":"Keep"}"#)
                .expect("deserialize frontend decision");

        assert_eq!(decision.action, DuplicateAction::Keep);
        assert!(
            serde_json::from_str::<DuplicateDecision>(
                r#"{"candidateId":"candidate-1","action":"keep"}"#,
            )
            .is_err()
        );
    }

    #[test]
    fn invalid_rows_beyond_the_preview_block_save() {
        let mut contents =
            "Date,Description,Amount\n2026-12-01,Synthetic coffee,-4.25\n".to_string();
        for index in 0..50 {
            contents.push_str(&format!("2026-12-{index:02},Synthetic row,-1.00\n"));
        }
        contents.push_str("2026-12-31,,Missing description\n");
        let session = ImportSession::default();
        let preview = session
            .parse(
                "synthetic-checking".to_string(),
                vec![csv_file("long.csv", &contents)],
            )
            .expect("parse long CSV");

        assert_eq!(preview.files[0].rows.len(), PREVIEW_ROWS);
        assert!(
            preview.files[0]
                .errors
                .iter()
                .any(|error| error.contains("incomplete"))
        );
        assert!(session.save(Vec::new()).is_err());
    }

    #[test]
    fn cancel_clears_both_draft_and_saved_sources() {
        let session = ImportSession::default();
        session
            .parse(
                "synthetic-checking".to_string(),
                vec![csv_file(
                    "statement.csv",
                    "Date,Description,Amount\n2026-12-01,Synthetic coffee,-4.25\n",
                )],
            )
            .expect("parse");
        session.save(Vec::new()).expect("save");
        session.cancel().expect("cancel");

        let data = session.data.lock().expect("session state");
        assert!(data.draft.is_none());
        assert!(data.saved.is_none());
    }

    #[test]
    fn rejects_per_file_and_aggregate_size_limits() {
        let oversized = StatementFile {
            name: "large.csv".to_string(),
            bytes: vec![0; MAX_FILE_BYTES + 1],
        };
        assert!(validate_sources(&[oversized]).is_err());

        let files = (0..3)
            .map(|index| StatementFile {
                name: format!("part-{index}.csv"),
                bytes: vec![0; 18 * 1024 * 1024],
            })
            .collect::<Vec<_>>();
        assert!(validate_sources(&files).is_err());
    }

    #[test]
    fn unsupported_file_is_reported_without_replacing_the_batch() {
        let session = ImportSession::default();
        let preview = session
            .parse(
                "synthetic-checking".to_string(),
                vec![StatementFile {
                    name: "statement.txt".to_string(),
                    bytes: b"not supported".to_vec(),
                }],
            )
            .expect("retain unsupported source");

        assert!(preview.files[0].errors[0].contains("Unsupported file type"));
        assert!(session.save(Vec::new()).is_err());
    }

    fn decode_base64(input: &str) -> Vec<u8> {
        fn value(character: u8) -> u8 {
            match character {
                b'A'..=b'Z' => character - b'A',
                b'a'..=b'z' => character - b'a' + 26,
                b'0'..=b'9' => character - b'0' + 52,
                b'+' => 62,
                b'/' => 63,
                _ => 0,
            }
        }

        let encoded = input.as_bytes();
        let mut output = Vec::new();
        for chunk in encoded.chunks(4) {
            let buffer = (u32::from(value(chunk[0])) << 18)
                | (u32::from(value(chunk[1])) << 12)
                | (u32::from(value(chunk.get(2).copied().unwrap_or(b'='))) << 6)
                | u32::from(value(chunk.get(3).copied().unwrap_or(b'=')));
            output.push((buffer >> 16) as u8);
            if chunk.get(2).copied() != Some(b'=') {
                output.push((buffer >> 8) as u8);
            }
            if chunk.get(3).copied() != Some(b'=') {
                output.push(buffer as u8);
            }
        }
        output
    }
}
