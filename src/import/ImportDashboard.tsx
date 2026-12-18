import {
  useEffect,
  useRef,
  useState,
  type ChangeEvent,
  type DragEvent,
} from "react";
import {
  cancelStatementBatch,
  listSyntheticAccounts,
  prepareStatementBatch,
  saveStatementBatch,
  updateStatementMapping,
} from "./api";
import type {
  ColumnMapping,
  DuplicateAction,
  ImportPreview,
  SaveResult,
  StatementFile,
  SyntheticAccount,
} from "./types";

const MAX_FILE_BYTES = 20 * 1024 * 1024;
const MAX_BATCH_BYTES = 50 * 1024 * 1024;
const ACCEPTED_EXTENSIONS = /\.(csv|xlsx)$/i;

type Screen = "select" | "loading" | "review" | "saved";

function errorMessage(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return "The statement review could not be completed. Please try again.";
}

function validFileSet(files: File[]): string | null {
  const unsupported = files.find((file) => !ACCEPTED_EXTENSIONS.test(file.name));
  if (unsupported) {
    return `${unsupported.name} is not supported. Choose a CSV or XLSX file.`;
  }
  const oversized = files.find((file) => file.size > MAX_FILE_BYTES);
  if (oversized) {
    return `${oversized.name} is larger than 20 MiB.`;
  }
  if (files.reduce((total, file) => total + file.size, 0) > MAX_BATCH_BYTES) {
    return "The selected files are larger than the 50 MiB batch limit.";
  }
  return null;
}

async function serializeFile(file: File): Promise<StatementFile> {
  const buffer = await file.arrayBuffer();
  return { name: file.name, bytes: Array.from(new Uint8Array(buffer)) };
}

function UploadIcon() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <path d="M12 16V4m0 0L7 9m5-5 5 5M5 14v4.5A1.5 1.5 0 0 0 6.5 20h11a1.5 1.5 0 0 0 1.5-1.5V14" />
    </svg>
  );
}

function FileIcon() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <path d="M7 3h7l4 4v14H7zM14 3v5h5M10 12h5m-5 4h5" />
    </svg>
  );
}

export function ImportDashboard() {
  const browseRef = useRef<HTMLInputElement>(null);
  const reviewHeadingRef = useRef<HTMLHeadingElement>(null);
  const operationRef = useRef(false);
  const [screen, setScreen] = useState<Screen>("select");
  const [accounts, setAccounts] = useState<SyntheticAccount[]>([]);
  const [accountId, setAccountId] = useState("");
  const [selectedFiles, setSelectedFiles] = useState<File[]>([]);
  const [preview, setPreview] = useState<ImportPreview | null>(null);
  const [decisions, setDecisions] = useState<Record<string, DuplicateAction>>({});
  const [saved, setSaved] = useState<SaveResult | null>(null);
  const [dragActive, setDragActive] = useState(false);
  const [status, setStatus] = useState("Choose statement files to begin.");
  const [error, setError] = useState("");
  const [operationBusy, setOperationBusy] = useState(false);

  useEffect(() => {
    void listSyntheticAccounts()
      .then((available) => {
        // No account is preselected: the accepted DESIGN requires the user to choose one.
        setAccounts(available);
      })
      .catch((loadError: unknown) => {
        setError(errorMessage(loadError));
      });
  }, []);

  useEffect(() => {
    if (screen === "review") {
      reviewHeadingRef.current?.focus();
    }
  }, [screen]);

  function chooseFiles(files: File[]) {
    const validation = validFileSet(files);
    if (validation) {
      setError(validation);
      return;
    }
    setSelectedFiles(files);
    setError("");
    setStatus(
      `${files.length} ${files.length === 1 ? "file" : "files"} selected. Choose an account, then review.`,
    );
  }

  function onFileChange(event: ChangeEvent<HTMLInputElement>) {
    chooseFiles(Array.from(event.target.files ?? []));
    event.target.value = "";
  }

  function onDrop(event: DragEvent<HTMLDivElement>) {
    event.preventDefault();
    setDragActive(false);
    chooseFiles(Array.from(event.dataTransfer.files));
  }

  async function openReview() {
    if (selectedFiles.length === 0 || !accountId || operationRef.current) return;
    operationRef.current = true;
    setOperationBusy(true);
    setScreen("loading");
    setError("");
    setStatus("Reading statement files locally...");
    try {
      const files = await Promise.all(selectedFiles.map(serializeFile));
      const nextPreview = await prepareStatementBatch(accountId, files);
      setPreview(nextPreview);
      setDecisions({});
      setScreen("review");
      setStatus(
        `${nextPreview.rowCount} rows ready for mapping review. Nothing has been saved.`,
      );
    } catch (reviewError: unknown) {
      setError(errorMessage(reviewError));
      setScreen("select");
      setStatus("No batch was staged. Review the message and try again.");
    } finally {
      operationRef.current = false;
      setOperationBusy(false);
    }
  }

  async function changeMapping(
    fileId: string,
    key: keyof ColumnMapping,
    value: string,
  ) {
    if (!preview || operationRef.current) return;
    const file = preview.files.find((candidate) => candidate.id === fileId);
    if (!file) return;
    const mapping: ColumnMapping = {
      ...file.mapping,
      [key]: value === "" ? null : Number(value),
    };
    operationRef.current = true;
    setOperationBusy(true);
    setStatus("Updating the detected mapping...");
    try {
      const nextPreview = await updateStatementMapping(fileId, mapping);
      setPreview(nextPreview);
      setDecisions({});
      setError("");
      setStatus("Mapping updated. Review candidate rows before saving.");
    } catch (mappingError: unknown) {
      setError(errorMessage(mappingError));
      setStatus("The mapping could not be updated.");
    } finally {
      operationRef.current = false;
      setOperationBusy(false);
    }
  }

  async function saveBatch() {
    if (!preview || operationRef.current) return;
    const unresolved = preview.candidates.filter(
      (candidate) => decisions[candidate.id] === undefined,
    );
    if (unresolved.length > 0) {
      setError("Review every uncertain duplicate as Keep or Skip before saving.");
      return;
    }
    operationRef.current = true;
    setOperationBusy(true);
    setScreen("loading");
    setStatus("Saving the staged batch for this session...");
    setError("");
    try {
      const result = await saveStatementBatch(
        preview.candidates.map((candidate) => ({
          candidateId: candidate.id,
          action: decisions[candidate.id],
        })),
      );
      setSaved(result);
      setScreen("saved");
      setStatus("The staged batch is saved in this session. No ledger rows were created.");
    } catch (saveError: unknown) {
      setScreen("review");
      setError(errorMessage(saveError));
      setStatus("The staged batch was not changed.");
    } finally {
      operationRef.current = false;
      setOperationBusy(false);
    }
  }

  async function cancelBatch() {
    if (operationRef.current) return;
    operationRef.current = true;
    setOperationBusy(true);
    setStatus("Cancelling the staged batch...");
    try {
      await cancelStatementBatch();
      resetSelection("The staged batch was cancelled. No files were saved.");
    } catch (cancelError: unknown) {
      setError(errorMessage(cancelError));
      setStatus("The staged batch could not be cancelled.");
    } finally {
      operationRef.current = false;
      setOperationBusy(false);
    }
  }

  function resetSelection(message: string) {
    setScreen("select");
    setSelectedFiles([]);
    setPreview(null);
    setSaved(null);
    setDecisions({});
    setAccountId("");
    setError("");
    setStatus(message);
  }

  async function startAgain() {
    if (operationRef.current) return;
    operationRef.current = true;
    setOperationBusy(true);
    try {
      await cancelStatementBatch();
      resetSelection("Choose statement files to begin a new review.");
    } catch (cancelError: unknown) {
      setError(errorMessage(cancelError));
    } finally {
      operationRef.current = false;
      setOperationBusy(false);
    }
  }

  const reviewBlocked =
    operationBusy ||
    !preview ||
    preview.files.some(
      (file) =>
        file.errors.length > 0 ||
        file.rows.some((row) => row.issues.length > 0),
    );

  return (
    <div className="import-dashboard">
      <header className="dashboard-header">
        <div>
          <h1>
            {screen === "review"
              ? "Review your statement"
              : screen === "saved"
                ? "Staged for review"
                : "Bring a statement into focus"}
          </h1>
          <p className="intro">
            {screen === "review"
              ? "Confirm the column map and uncertain rows. Saving keeps this batch only in the current session."
              : "Choose a statement, confirm its account, and review every row before anything moves into the ledger."}
          </p>
        </div>
        <div className="session-badge">
          <span aria-hidden="true" />
          Local session only
        </div>
      </header>

      <p className="sr-only" role="status" aria-live="polite">
        {status}
      </p>
      {error ? (
        <div className="notice notice-error" role="alert">
          <strong>Review needed</strong>
          <span>{error}</span>
        </div>
      ) : null}

      {screen === "select" ? (
        <section className="selection-flow" aria-labelledby="select-heading">
          <div
            className={`drop-zone${dragActive ? " is-dragging" : ""}`}
            onDragEnter={(event) => {
              event.preventDefault();
              setDragActive(true);
            }}
            onDragOver={(event) => event.preventDefault()}
            onDragLeave={() => setDragActive(false)}
            onDrop={onDrop}
          >
            <div className="drop-icon">
              <UploadIcon />
            </div>
            <h2 id="select-heading">
              {dragActive ? "Drop to select" : "Drop CSV or XLSX files here"}
            </h2>
            <p>
              Add one or more files up to 20 MiB each and 50 MiB per batch. Files
              stay local and are not saved automatically.
            </p>
            <button
              className="button button-primary"
              type="button"
              onClick={() => browseRef.current?.click()}
            >
              Browse files
            </button>
            <input
              ref={browseRef}
              className="sr-only"
              type="file"
              accept=".csv,.xlsx,text/csv,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
              multiple
              onChange={onFileChange}
            />
          </div>

          {selectedFiles.length > 0 ? (
            <div className="selection-details">
              <section className="selection-card" aria-labelledby="files-heading">
                <div className="section-heading">
                  <div>
                    <p className="section-number">01</p>
                    <h2 id="files-heading">Selected files</h2>
                  </div>
                  <button
                    className="text-button"
                    type="button"
                    onClick={() => setSelectedFiles([])}
                  >
                    Clear
                  </button>
                </div>
                <ul className="file-list">
                  {selectedFiles.map((file) => (
                    <li key={`${file.name}-${file.size}`}>
                      <span className="file-icon">
                        <FileIcon />
                      </span>
                      <span>
                        <strong>{file.name}</strong>
                        <small>{(file.size / 1024).toFixed(1)} KiB</small>
                      </span>
                    </li>
                  ))}
                </ul>
              </section>

              <section className="selection-card" aria-labelledby="account-heading">
                <div className="section-heading">
                  <div>
                    <p className="section-number">02</p>
                    <h2 id="account-heading">Target account</h2>
                  </div>
                </div>
                <label htmlFor="target-account">Choose one account for this batch</label>
                <select
                  id="target-account"
                  value={accountId}
                  onChange={(event) => setAccountId(event.target.value)}
                  disabled={accounts.length === 0}
                >
                  <option value="">
                    {accounts.length === 0 ? "Loading synthetic accounts..." : "Choose an account"}
                  </option>
                  {accounts.map((account) => (
                    <option key={account.id} value={account.id}>
                      {account.name} · {account.currencyCode}
                    </option>
                  ))}
                </select>
                <p className="field-note">
                  This increment uses the synthetic account fixtures only.
                </p>
              </section>

              <div className="selection-action">
                <button
                  className="button button-primary"
                  type="button"
                  disabled={!accountId}
                  onClick={() => void openReview()}
                >
                  Open review
                  <span aria-hidden="true">→</span>
                </button>
                <p>Nothing is committed from this screen.</p>
              </div>
            </div>
          ) : (
            <div className="privacy-note">
              <span aria-hidden="true">↳</span>
              <p>
                <strong>Local by design.</strong> Selected bytes remain in the
                current session for review and are discarded when the app closes.
              </p>
            </div>
          )}
        </section>
      ) : null}

      {screen === "loading" ? (
        <section className="loading-card" aria-live="polite" aria-busy="true">
          <span className="spinner" aria-hidden="true" />
          <h2>Reading statements locally</h2>
          <p>{status}</p>
        </section>
      ) : null}

      {screen === "review" && preview ? (
        <section className="review-flow" aria-labelledby="review-heading">
          <div className="review-toolbar">
            <div>
              <h2 id="review-heading" ref={reviewHeadingRef} tabIndex={-1}>
                {preview.accountName}
              </h2>
              <p>
                {preview.files.length} files · {preview.rowCount} rows ·{" "}
                {preview.candidates.length} uncertain{" "}
                {preview.candidates.length === 1 ? "match" : "matches"}
              </p>
            </div>
            <button
              className="button button-quiet"
              type="button"
              disabled={operationBusy}
              onClick={() => void cancelBatch()}
            >
              Cancel batch
            </button>
          </div>

          <div className="review-files">
            {preview.files.map((file, fileIndex) => (
              <article className="review-file" key={file.id}>
                <header>
                  <div>
                    <span className="review-file-index">
                      {(fileIndex + 1).toString().padStart(2, "0")}
                    </span>
                    <div>
                      <h3>{file.name}</h3>
                      <p>
                        {file.sheetName ? `${file.sheetName} · ` : ""}
                        {file.rowCount} rows · showing {file.rows.length}
                      </p>
                    </div>
                  </div>
                  <span className={`file-state${file.errors.length ? " has-errors" : ""}`}>
                    {file.errors.length ? "Needs review" : "Parsed"}
                  </span>
                </header>

                {file.errors.length ? (
                  <div className="inline-errors" role="alert">
                    {file.errors.map((message) => (
                      <p key={message}>{message}</p>
                    ))}
                  </div>
                ) : null}

                {file.headers.length > 0 ? (
                  <>
                    <div className="mapping-grid" aria-label={`Column mapping for ${file.name}`}>
                      {(["date", "description", "amount"] as const).map((field) => (
                        <label key={field}>
                          <span>{field}</span>
                          <select
                            disabled={operationBusy}
                            value={file.mapping[field] ?? ""}
                            onChange={(event) =>
                              void changeMapping(file.id, field, event.target.value)
                            }
                          >
                            <option value="">Choose column</option>
                            {file.headers.map((header, index) => (
                              <option key={`${header}-${index}`} value={index}>
                                {header || `Column ${index + 1}`}
                              </option>
                            ))}
                          </select>
                        </label>
                      ))}
                    </div>

                    <div className="preview-table-wrap" tabIndex={0}>
                      <table>
                        <caption>
                          First {file.rows.length} data rows from {file.name}
                        </caption>
                        <thead>
                          <tr>
                            <th scope="col">Row</th>
                            {file.headers.map((header, index) => (
                              <th scope="col" key={`${header}-${index}`}>
                                {header || `Column ${index + 1}`}
                              </th>
                            ))}
                          </tr>
                        </thead>
                        <tbody>
                          {file.rows.map((row) => (
                            <tr key={row.id} className={row.issues.length ? "row-warning" : ""}>
                              <th scope="row">{row.rowNumber}</th>
                              {row.cells.map((cell, index) => (
                                <td key={`${row.id}-${index}`} title={row.issues.join(" ")}>
                                  {cell || <span className="empty-cell">Empty</span>}
                                </td>
                              ))}
                            </tr>
                          ))}
                        </tbody>
                      </table>
                    </div>
                  </>
                ) : null}
              </article>
            ))}
          </div>

          {preview.candidates.length > 0 ? (
            <section className="candidate-section" aria-labelledby="candidates-heading">
              <div>
                <p className="section-number">Review required</p>
                <h2 id="candidates-heading">Uncertain duplicate candidates</h2>
                <p>
                  Equal values are not proof of duplication. Decide each case
                  explicitly; no candidate is suppressed automatically.
                </p>
              </div>
              <div className="candidate-list">
                {preview.candidates.map((candidate, index) => (
                  <fieldset key={candidate.id}>
                    <legend>Candidate {index + 1}</legend>
                    <p>
                      {candidate.fileNames[0]} row {candidate.rowNumbers[0]} and{" "}
                      {candidate.fileNames[1]} row {candidate.rowNumbers[1]}
                    </p>
                    <div className="decision-options">
                      <label>
                        <input
                          type="radio"
                          disabled={operationBusy}
                          name={candidate.id}
                          value="Keep"
                          checked={decisions[candidate.id] === "Keep"}
                          onChange={() =>
                            setDecisions((current) => ({
                              ...current,
                              [candidate.id]: "Keep",
                            }))
                          }
                        />
                        Keep both
                      </label>
                      <label>
                        <input
                          type="radio"
                          disabled={operationBusy}
                          name={candidate.id}
                          value="Skip"
                          checked={decisions[candidate.id] === "Skip"}
                          onChange={() =>
                            setDecisions((current) => ({
                              ...current,
                              [candidate.id]: "Skip",
                            }))
                          }
                        />
                        Skip candidate
                      </label>
                    </div>
                  </fieldset>
                ))}
              </div>
            </section>
          ) : null}

          <div className="review-confirmation">
            <div>
              <strong>Ready to stage, not commit</strong>
              <p>
                Save keeps this reviewed batch in the current app session only.
                Closing or restarting clears it.
              </p>
            </div>
            <div className="confirmation-actions">
              <button
                className="button button-quiet"
                type="button"
                disabled={operationBusy}
                onClick={() => void cancelBatch()}
              >
                Cancel
              </button>
              <button
                className="button button-primary"
                type="button"
                disabled={reviewBlocked}
                onClick={() => void saveBatch()}
              >
                Save staged batch
              </button>
            </div>
          </div>
        </section>
      ) : null}

      {screen === "saved" && saved ? (
        <section className="success-card" aria-labelledby="success-heading">
          <span className="success-mark" aria-hidden="true">✓</span>
          <h2 id="success-heading">Statement batch saved for review</h2>
          <p>
            {saved.fileCount} {saved.fileCount === 1 ? "file" : "files"} and{" "}
            {saved.rowCount} rows are held in this session. No ledger transactions
            were created.
          </p>
          {saved.keptDuplicates + saved.skippedDuplicates > 0 ? (
            <p className="success-detail">
              {saved.keptDuplicates} candidate decisions kept ·{" "}
              {saved.skippedDuplicates} skipped
            </p>
          ) : null}
          <button className="button button-primary" type="button" onClick={() => void startAgain()}>
            Stage another statement
          </button>
        </section>
      ) : null}
    </div>
  );
}
