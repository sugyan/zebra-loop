/// <reference types="node" />
import { readFileSync } from "node:fs";
import ts from "typescript";
import { describe, expect, it } from "vitest";

/** The path of a module without its ending, from an import in a file of `src/`. */
const moduleOf = (specifier: string, file: string) =>
  new URL(specifier, new URL(file, "file:///src/")).pathname;

function parse(file: string): ts.SourceFile {
  const text = readFileSync(new URL(`../${file}`, import.meta.url), "utf8");
  return ts.createSourceFile(file, text, ts.ScriptTarget.Latest);
}

/** The types that the entry of the package exports under their own names. */
const exported = new Set(
  parse("index.ts").statements.flatMap((statement) => {
    if (
      !ts.isExportDeclaration(statement) ||
      !statement.isTypeOnly ||
      !statement.exportClause ||
      !ts.isNamedExports(statement.exportClause)
    ) {
      return [];
    }
    const { text } = statement.moduleSpecifier as ts.StringLiteral;
    return statement.exportClause.elements
      .filter(({ propertyName }) => !propertyName)
      .map(({ name }) => `${name.text} of ${moduleOf(text, "index.ts")}`);
  }),
);

/**
 * What a file takes from others: each type of an `import type { … }` by its name
 * and its module, and anything else as it is written.
 */
function takenBy(file: string): string[] {
  const source = parse(file);
  const taken: string[] = [];
  const visit = (node: ts.Node) => {
    if (ts.isImportDeclaration(node)) {
      const { importClause, moduleSpecifier } = node;
      const names = importClause?.namedBindings;
      if (
        importClause?.phaseModifier === ts.SyntaxKind.TypeKeyword &&
        names &&
        ts.isNamedImports(names)
      ) {
        const from = moduleOf((moduleSpecifier as ts.StringLiteral).text, file);
        for (const { name, propertyName } of names.elements) {
          taken.push(`${(propertyName ?? name).text} of ${from}`);
        }
      } else {
        taken.push(node.getText(source));
      }
    } else if (
      ts.isImportEqualsDeclaration(node) ||
      ts.isImportTypeNode(node) ||
      (ts.isExportDeclaration(node) && node.moduleSpecifier) ||
      (ts.isCallExpression(node) &&
        node.expression.kind === ts.SyntaxKind.ImportKeyword)
    ) {
      taken.push(node.getText(source));
    } else {
      ts.forEachChild(node, visit);
    }
  };
  visit(source);
  return taken;
}

describe("the file of a language", () => {
  it.each(["messages/en.ts", "messages/ja.ts"])(
    "%s takes nothing but types that the package exports",
    (file) => {
      const taken = takenBy(file);
      expect(taken).toContain("Messages of /src/messages/types");
      expect(taken.filter((what) => !exported.has(what))).toEqual([]);
    },
  );
});
