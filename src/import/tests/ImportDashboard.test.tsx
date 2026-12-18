// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { ImportDashboard } from "../ImportDashboard";
import type { ImportPreview, SaveResult, SyntheticAccount } from "../types";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
}));

const invokeMock = vi.mocked(invoke);
const accounts: SyntheticAccount[] = [
  {
    id: "synthetic-checking",
    name: "Synthetic checking",
    currencyCode: "USD",
    currencyExponent: 2,
  },
];

let root: Root | null = null;
let container: HTMLDivElement | null = null;

beforeEach(() => {
  (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT =
    true;
  container = document.createElement("div");
  document.body.append(container);
  root = createRoot(container);
});

afterEach(async () => {
  await act(async () => root?.unmount());
  container?.remove();
  root = null;
  container = null;
  vi.clearAllMocks();
});

async function renderDashboard() {
  await act(async () => {
    root?.render(<ImportDashboard />);
    await Promise.resolve();
  });
}

function mockAccounts() {
  invokeMock.mockImplementation((command) => {
    if (command === "list_synthetic_accounts") {
      return Promise.resolve(accounts);
    }
    return Promise.reject(new Error(`Unexpected command: ${command}`));
  });
}

function button(label: string): HTMLButtonElement {
  const match = Array.from(document.querySelectorAll("button")).find(
    (candidate) => candidate.textContent?.trim().includes(label),
  );
  if (!match) throw new Error(`Button not found: ${label}`);
  return match;
}

function statementFile(name: string, contents = "synthetic content"): File {
  const bytes = new TextEncoder().encode(contents);
  return {
    name,
    size: bytes.byteLength,
    type: "text/csv",
    arrayBuffer: async () => bytes.buffer,
  } as File;
}

async function chooseFiles(files: File[]) {
  const input = document.querySelector('input[type="file"]') as HTMLInputElement;
  Object.defineProperty(input, "files", {
    configurable: true,
    value: files,
  });
  await act(async () => {
    input.dispatchEvent(new Event("change", { bubbles: true }));
  });
}

/** Selects a target account the way a user does, through the account list. */
async function chooseAccount(accountId: string) {
  const select = document.querySelector("#target-account") as HTMLSelectElement;
  const setValue = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, "value")?.set;
  setValue?.call(select, accountId);
  await act(async () => {
    select.dispatchEvent(new Event("change", { bubbles: true }));
  });
}

function preview(overrides: Partial<ImportPreview> = {}): ImportPreview {
  return {
    accountId: "synthetic-checking",
    accountName: "Synthetic checking",
    rowCount: 1,
    candidates: [],
    files: [
      {
        id: "source-0",
        name: "statement.csv",
        sheetName: null,
        headers: ["Date", "Description", "Amount"],
        mapping: { date: 0, description: 1, amount: 2 },
        rowCount: 1,
        errors: [],
        rows: [
          {
            id: "source-0:2",
            rowNumber: 2,
            cells: ["2026-12-01", "Synthetic coffee", "-4.25"],
            issues: [],
          },
        ],
      },
    ],
    ...overrides,
  };
}

describe("ImportDashboard AC-1, AC-2, and AC-3", () => {
  it("keeps the dashboard empty until files are selected and supports keyboard browse", async () => {
    mockAccounts();
    await renderDashboard();

    expect(document.body.textContent).toContain(
      "Drop CSV or XLSX files here",
    );
    expect(button("Browse files").disabled).toBe(false);
    expect(() => button("Open review")).toThrow("Button not found");
  });

  it("preselects no account and opens review only after the user chooses one", async () => {
    mockAccounts();
    await renderDashboard();
    await chooseFiles([statementFile("statement.csv")]);

    const select = document.querySelector("#target-account") as HTMLSelectElement;
    expect(select.value).toBe("");
    expect(button("Open review").disabled).toBe(true);

    await chooseAccount("synthetic-checking");
    expect(select.value).toBe("synthetic-checking");
    expect(button("Open review").disabled).toBe(false);
    expect(invokeMock).not.toHaveBeenCalledWith(
      "parse_statement_batch",
      expect.anything(),
    );
  });

  it("requires an account and explicit review before saving a selected file", async () => {
    const parsed = preview();
    const saved: SaveResult = {
      accountId: "synthetic-checking",
      fileCount: 1,
      rowCount: 1,
      keptDuplicates: 0,
      skippedDuplicates: 0,
    };
    invokeMock.mockImplementation((command) => {
      if (command === "list_synthetic_accounts") return Promise.resolve(accounts);
      if (command === "parse_statement_batch") return Promise.resolve(parsed);
      if (command === "save_staged_batch") return Promise.resolve(saved);
      return Promise.reject(new Error(`Unexpected command: ${command}`));
    });
    await renderDashboard();

    await chooseFiles([statementFile("statement.csv")]);
    expect(invokeMock).not.toHaveBeenCalledWith(
      "parse_statement_batch",
      expect.anything(),
    );

    await chooseAccount("synthetic-checking");
    await act(async () => {
      button("Open review").click();
      await Promise.resolve();
    });
    expect(invokeMock).toHaveBeenCalledWith(
      "parse_statement_batch",
      expect.objectContaining({
        accountId: "synthetic-checking",
        files: [expect.objectContaining({ name: "statement.csv" })],
      }),
    );
    expect(document.activeElement).toBe(
      document.querySelector("#review-heading"),
    );

    await act(async () => {
      button("Save staged batch").click();
      await Promise.resolve();
    });
    expect(document.body.textContent).toContain(
      "Statement batch saved for review",
    );
    expect(document.body.textContent).toContain("No ledger transactions");
  });

  it("shows recoverable parser errors and cancels without silently saving", async () => {
    const errored = preview({
      rowCount: 0,
      files: [
        {
          ...preview().files[0],
          rows: [],
          rowCount: 0,
          errors: ["CSV row 2 has a different column count."],
        },
      ],
    });
    invokeMock.mockImplementation((command) => {
      if (command === "list_synthetic_accounts") return Promise.resolve(accounts);
      if (command === "parse_statement_batch") return Promise.resolve(errored);
      if (command === "cancel_staged_batch") return Promise.resolve();
      return Promise.reject(new Error(`Unexpected command: ${command}`));
    });
    await renderDashboard();
    await chooseFiles([statementFile("broken.csv")]);
    await chooseAccount("synthetic-checking");
    await act(async () => {
      button("Open review").click();
      await Promise.resolve();
    });

    expect(document.body.textContent).toContain(
      "CSV row 2 has a different column count.",
    );
    expect(button("Save staged batch").disabled).toBe(true);
    await act(async () => {
      button("Cancel batch").click();
      await Promise.resolve();
    });
    expect(document.body.textContent).toContain(
      "The staged batch was cancelled.",
    );
    expect(invokeMock).not.toHaveBeenCalledWith(
      "save_staged_batch",
      expect.anything(),
    );
    // A new batch needs a new account choice; the cancelled choice is not carried over.
    await chooseFiles([statementFile("next.csv")]);
    expect((document.querySelector("#target-account") as HTMLSelectElement).value).toBe("");
  });

  it("waits for explicit duplicate decisions before saving", async () => {
    const candidatePreview = preview({
      rowCount: 2,
      candidates: [
        {
          id: "candidate-1",
          fileNames: ["statement.csv", "statement.csv"],
          rowNumbers: [2, 3],
          rowIds: ["source-0:2", "source-0:3"],
        },
      ],
    });
    invokeMock.mockImplementation((command) => {
      if (command === "list_synthetic_accounts") return Promise.resolve(accounts);
      if (command === "parse_statement_batch") return Promise.resolve(candidatePreview);
      if (command === "save_staged_batch") {
        return Promise.resolve({
          accountId: "synthetic-checking",
          fileCount: 1,
          rowCount: 2,
          keptDuplicates: 1,
          skippedDuplicates: 0,
        } satisfies SaveResult);
      }
      return Promise.reject(new Error(`Unexpected command: ${command}`));
    });
    await renderDashboard();
    await chooseFiles([statementFile("statement.csv")]);
    await chooseAccount("synthetic-checking");
    await act(async () => {
      button("Open review").click();
      await Promise.resolve();
    });

    await act(async () => {
      button("Save staged batch").click();
      await Promise.resolve();
    });
    expect(document.body.textContent).toContain(
      "Review every uncertain duplicate",
    );
    expect(invokeMock).not.toHaveBeenCalledWith(
      "save_staged_batch",
      expect.anything(),
    );

    const keep = document.querySelector(
      'input[type="radio"][value="Keep"]',
    ) as HTMLInputElement;
    await act(async () => {
      keep.click();
      await Promise.resolve();
    });
    await act(async () => {
      button("Save staged batch").click();
      await Promise.resolve();
    });
    expect(invokeMock).toHaveBeenCalledWith("save_staged_batch", {
      decisions: [{ candidateId: "candidate-1", action: "Keep" }],
    });
  });

  it("serializes mapping updates and blocks Save while a mapping request is pending", async () => {
    const parsed = preview();
    let resolveMapping: (value: ImportPreview) => void = () => {};
    const mappingResult = new Promise<ImportPreview>((resolve) => {
      resolveMapping = resolve;
    });
    invokeMock.mockImplementation((command) => {
      if (command === "list_synthetic_accounts") return Promise.resolve(accounts);
      if (command === "parse_statement_batch") return Promise.resolve(parsed);
      if (command === "update_statement_mapping") return mappingResult;
      return Promise.reject(new Error(`Unexpected command: ${command}`));
    });
    await renderDashboard();
    await chooseFiles([statementFile("statement.csv")]);
    await chooseAccount("synthetic-checking");
    await act(async () => {
      button("Open review").click();
      await Promise.resolve();
    });

    const mappingSelect = document.querySelector(
      ".mapping-grid select",
    ) as HTMLSelectElement;
    mappingSelect.value = "1";
    await act(async () => {
      mappingSelect.dispatchEvent(new Event("change", { bubbles: true }));
      mappingSelect.dispatchEvent(new Event("change", { bubbles: true }));
      await Promise.resolve();
    });

    expect(
      invokeMock.mock.calls.filter(
        ([command]) => command === "update_statement_mapping",
      ),
    ).toHaveLength(1);
    expect(mappingSelect.disabled).toBe(true);
    expect(button("Save staged batch").disabled).toBe(true);

    await act(async () => {
      resolveMapping(parsed);
      await mappingResult;
    });
    expect(button("Save staged batch").disabled).toBe(false);
  });

  it("blocks Save while cancellation is pending", async () => {
    const parsed = preview();
    let resolveCancel: () => void = () => {};
    const cancellation = new Promise<void>((resolve) => {
      resolveCancel = resolve;
    });
    invokeMock.mockImplementation((command) => {
      if (command === "list_synthetic_accounts") return Promise.resolve(accounts);
      if (command === "parse_statement_batch") return Promise.resolve(parsed);
      if (command === "cancel_staged_batch") return cancellation;
      if (command === "save_staged_batch") {
        return Promise.reject(new Error("Save should not run during cancellation"));
      }
      return Promise.reject(new Error(`Unexpected command: ${command}`));
    });
    await renderDashboard();
    await chooseFiles([statementFile("statement.csv")]);
    await chooseAccount("synthetic-checking");
    await act(async () => {
      button("Open review").click();
      await Promise.resolve();
    });

    await act(async () => {
      button("Cancel batch").click();
      await Promise.resolve();
    });
    expect(button("Save staged batch").disabled).toBe(true);
    expect(
      invokeMock.mock.calls.filter(
        ([command]) => command === "save_staged_batch",
      ),
    ).toHaveLength(0);

    await act(async () => {
      resolveCancel();
      await cancellation;
    });
    expect(document.body.textContent).toContain(
      "The staged batch was cancelled.",
    );
  });

  it("supports dropping files and rejects unsupported files locally", async () => {
    mockAccounts();
    await renderDashboard();
    const zone = document.querySelector(".drop-zone") as HTMLDivElement;
    const drop = new Event("drop", { bubbles: true }) as DragEvent;
    Object.defineProperty(drop, "dataTransfer", {
      value: { files: [statementFile("statement.pdf")] },
    });
    await act(async () => zone.dispatchEvent(drop));

    expect(document.body.textContent).toContain(
      "statement.pdf is not supported",
    );
    expect(document.body.textContent).not.toContain("Selected files");
  });
});
