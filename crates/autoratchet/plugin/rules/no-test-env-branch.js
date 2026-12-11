import {
  findConstValue,
  findFunction,
  findInside,
  isConstant,
  isProductionFile,
  isUndefined,
  nameOf,
  unwrap,
} from '../shared/syntax.js';

const variable = /^(?:process|import\.meta)\.env(?:\??\.(\w+)|\[['"](\w+)['"]\])$/;
const modes = new Set(['APP_ENV', 'BABEL_ENV', 'ENV', 'ENVIRONMENT', 'MODE', 'NODE_ENV']);

const flags = new Set([
  'IS_TEST',
  'JEST_WORKER_ID',
  'NODE_TEST_CONTEXT',
  'TEST',
  'TESTING',
  'VITEST',
  'VITEST_POOL_ID',
  'VITEST_WORKER_ID',
]);

function readVariable(sourceCode, node) {
  const [, name, quoted] = variable.exec(sourceCode.getText(unwrap(node))) ?? [];

  return name ?? quoted;
}

// Anything that does more than read a value.
const work = [
  'AssignmentExpression',
  'AwaitExpression',
  'CallExpression',
  'ForOfStatement',
  'ImportExpression',
  'NewExpression',
  'TaggedTemplateExpression',
  'ThrowStatement',
  'UnaryExpression',
  'UpdateExpression',
  'YieldExpression',
];

const isWork = ({ operator, type }) => type !== 'UnaryExpression' || operator === 'delete';

// Words in the names of functions that answer whether something passed.
const verdicts = new Set([
  'admin',
  'allowed',
  'authenticate',
  'authenticated',
  'authorize',
  'authorized',
  'captcha',
  'permission',
  'permissions',
  'permitted',
  'signature',
  'valid',
  'validate',
  'verified',
  'verify',
]);

const isCheck = (name) =>
  name.split(/(?=[A-Z])|_/).some((word) => verdicts.has(word.toLowerCase()));

const isTestMode = (node) => /^test(?:ing)?$/i.test(node.value);

/** True if a condition holds only in tests, false if it fails only in tests, else undefined. */
const conditions = {
  BinaryExpression(sourceCode, { left, operator, right }) {
    const comparesMode =
      (modes.has(readVariable(sourceCode, left)) && isTestMode(right)) ||
      (modes.has(readVariable(sourceCode, right)) && isTestMode(left));

    return comparesMode && /^[!=]==?$/.test(operator) ? operator.startsWith('=') : undefined;
  },
  Identifier(sourceCode, node, seen) {
    const value = findConstValue(sourceCode, node);

    // Constants can refer to themselves or each other.
    return value === undefined || seen.includes(value)
      ? undefined
      : isForTests(sourceCode, value, [...seen, value]);
  },
  LogicalExpression: (sourceCode, { left, right }, seen) =>
    [left, right].some((side) => isForTests(sourceCode, side, seen) === true) || undefined,
  UnaryExpression(sourceCode, { argument, operator }, seen) {
    const inner = operator === '!' ? isForTests(sourceCode, argument, seen) : undefined;

    return inner === undefined ? undefined : !inner;
  },
};

function isForTests(sourceCode, node, seen = []) {
  const condition = unwrap(node);

  return flags.has(readVariable(sourceCode, condition))
    ? true
    : conditions[condition.type]?.(sourceCode, condition, seen);
}

const isNullish = (node) => isUndefined(node) || node.raw === 'null' || node.operator === 'void';

/** An expression, or the value of the `const` it names. */
function resolve(sourceCode, node) {
  const value = unwrap(node);

  return value?.type === 'Identifier' && !isUndefined(value)
    ? unwrap(findConstValue(sourceCode, value))
    : value;
}

/** Whether a value is made up: constant, here or where it's declared, or a promise of one. */
function isMadeUp(sourceCode, node) {
  const value = unwrap(node);

  if (value?.type === 'CallExpression') {
    return (
      sourceCode.getText(value.callee) === 'Promise.resolve' &&
      value.arguments.length === 1 &&
      isMadeUp(sourceCode, value.arguments[0])
    );
  }

  const resolved = resolve(sourceCode, value);

  return isConstant(resolved) && !isNullish(resolved);
}

const isWithin = (outer, { range }) => range[0] >= outer.range[0] && range[1] <= outer.range[1];

/** Whether a function only picks a constant, such as a log level, so its test branch skips no work. */
function onlyPicksConstant(sourceCode, fn, branch) {
  const findOutside = (type) =>
    findInside(sourceCode, fn.body, type).filter((node) => !isWithin(branch, node));

  const returns = findOutside('ReturnStatement');
  // Deciding is what a check does, but a setting can depend on a plain value.
  const decisions = isCheck(nameOf(fn)) ? ['IfStatement', 'SwitchStatement'] : [];

  // Work before the `if` runs in tests too.
  const skipsWork = [...work, ...decisions]
    .flatMap((type) => findOutside(type))
    .some((node) => isWork(node) && node.range[0] > branch.parent.test.range[1]);

  return (
    !skipsWork &&
    returns.length > 0 &&
    returns.every(({ argument }) => isConstant(resolve(sourceCode, argument)))
  );
}

/** What runs after an `if` that returns, as a range inside the block around it. */
function restAfterReturn(node) {
  const { consequent, parent, range } = node;
  const last = consequent.type === 'BlockStatement' ? consequent.body.at(-1) : consequent;

  return last?.type === 'ReturnStatement' && parent.type === 'BlockStatement'
    ? { parent: node, range: [range[1], parent.range[1]] }
    : undefined;
}

/** Production code that gives tests a made-up result, so they pass without running it. */
export const noTestEnvBranchRule = {
  createOnce(context) {
    const report = (node, test) => {
      const condition = context.sourceCode.getText(test).replaceAll(/\s+/g, ' ');
      const name = nameOf(findFunction(node));
      context.report({ data: { condition, name }, messageId: 'testResult', node });
    };

    return {
      before: () => isProductionFile(context),
      ConditionalExpression(node) {
        const { sourceCode } = context;
        const { alternate, consequent, parent, test } = node;
        const forTests = isForTests(sourceCode, test);

        const isReturned =
          (parent.type === 'ReturnStatement' || parent.body === node) &&
          findFunction(node) !== null;

        if (forTests === undefined || !isReturned) {
          return;
        }

        const [result, real] = forTests ? [consequent, alternate] : [alternate, consequent];

        if (isMadeUp(sourceCode, result) && !isConstant(resolve(sourceCode, real))) {
          report(result, test);
        }
      },
      IfStatement(node) {
        const { sourceCode } = context;
        const forTests = isForTests(sourceCode, node.test);
        const fn = findFunction(node);
        const branch = forTests ? node.consequent : (node.alternate ?? restAfterReturn(node));

        if (forTests === undefined || !branch || !fn) {
          return;
        }

        if (onlyPicksConstant(sourceCode, fn, branch)) {
          return;
        }

        for (const statement of findInside(sourceCode, fn.body, 'ReturnStatement')) {
          if (isWithin(branch, statement) && isMadeUp(sourceCode, statement.argument)) {
            report(statement, node.test);
          }
        }
      },
    };
  },
  meta: {
    docs: { description: 'Disallow production code that returns a made-up result in tests.' },
    messages: {
      testResult:
        '`{{name}}` returns a made-up result when `{{condition}}`, so tests pass without running the real code. Remove the branch. If the real code is hard to test, pass in what it depends on.',
    },
    type: 'problem',
  },
};
