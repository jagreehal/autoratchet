import { relative, sep } from 'node:path';
import { resolveVariable } from './scope.js';

const nonProduction =
  /(?:^|\/)(?:__\w+__|tests?|specs?|e2e|cypress|playwright|mocks?|fixtures?|testing|test-?(?:utils?|helpers?)|\.?storybook|stories|seeds?|examples?|demos?|playground|sandbox|msw)\/|\.(?:test|spec|e2e|cy|stories|story|mock|fixture|seed|config|setup)\.[cm]?[jt]sx?$|(?:^|\/)(?:setup-?tests?|test-?(?:setup|utils?|helpers?)|seeds?)\.[cm]?[jt]sx?$/i;

/** Whether a file ships, rather than supporting tests, demos or tools. */
export const isProductionFile = ({ cwd, filename }) =>
  !nonProduction.test(relative(cwd, filename).split(sep).join('/'));

const wrappers = new Set([
  'ChainExpression',
  'ParenthesizedExpression',
  'TSAsExpression',
  'TSNonNullExpression',
  'TSSatisfiesExpression',
  'TSTypeAssertion',
]);

/** An expression without its parentheses and type assertions. */
export const unwrap = (node) => (wrappers.has(node?.type) ? unwrap(node.expression) : node);

const functions = new Set(['ArrowFunctionExpression', 'FunctionDeclaration', 'FunctionExpression']);

const isFunction = ({ type }) => functions.has(type);

export function findFunction(node) {
  const { parent } = node;

  return !parent || isFunction(parent) ? parent : findFunction(parent);
}

/** What a function is called: its own name, or that of the variable or member that holds it. */
export function nameOf(fn) {
  const { id, key } = fn.parent ?? {};

  return fn.id?.name ?? id?.name ?? key?.name ?? 'This function';
}

/** The nodes inside a node that run with it, so not those in nested functions. */
export function findInside(sourceCode, node, type) {
  const children = (sourceCode.visitorKeys[node.type] ?? [])
    .flatMap((key) => node[key])
    .filter((child) => Boolean(child) && !isFunction(child));

  return children.flatMap((child) => [
    ...(child.type === type ? [child] : []),
    ...findInside(sourceCode, child, type),
  ]);
}

/** The initial value of a `const`, or undefined. */
export function findConstValue(sourceCode, identifier) {
  const [definition] = resolveVariable(sourceCode, identifier)?.defs ?? [];
  const { id, init, parent } = definition?.node ?? {};

  return parent?.kind === 'const' && id?.type === 'Identifier' ? (init ?? undefined) : undefined;
}

export const isUndefined = (node) => node.type === 'Identifier' && node.name === 'undefined';

const constants = {
  ArrayExpression: ({ elements }) => elements.every((element) => isConstant(element)),
  Identifier: (node) => isUndefined(node),
  Literal: () => true,
  ObjectExpression: ({ properties }) =>
    properties.every(({ computed, value }) => computed === false && isConstant(value)),
  TemplateLiteral: ({ expressions }) => expressions.length === 0,
  UnaryExpression: ({ argument }) => isConstant(argument),
};

/** Whether an expression is written out in full, so it can't depend on anything. */
export function isConstant(node) {
  const expression = unwrap(node);

  return constants[expression?.type]?.(expression) ?? false;
}
