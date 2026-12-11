import { isConstant, isUndefined, unwrap } from '../shared/syntax.js';

const typeTest = /\.test-d\.[cm]?tsx?$|[./\\_-]types?\.(?:test|spec)\.[cm]?tsx?$/;

const arithmetic = {
  '*': (a, b) => a * b,
  '+': (a, b) => a + b,
  '-': (a, b) => a - b,
};

const evaluators = {
  BinaryExpression({ left, operator, right }) {
    const [a, b] = [evaluate(left), evaluate(right)];
    const apply = arithmetic[operator];

    // BigInts and numbers don't mix.
    return apply && Number.isFinite(a?.value) && Number.isFinite(b?.value)
      ? { value: apply(a.value, b.value) }
      : undefined;
  },
  Identifier: (node) => (isUndefined(node) ? { value: undefined } : undefined),
  Literal: ({ regex, value }) => (regex ? undefined : { value }),
  TemplateLiteral: ({ expressions, quasis }) =>
    expressions.length === 0 ? { value: quasis[0].value.cooked } : undefined,
  UnaryExpression({ argument, operator }) {
    const inner = evaluate(argument);

    if (!inner || !['!', '-'].includes(operator)) {
      return undefined;
    }

    return { value: operator === '!' ? !inner.value : -inner.value };
  },
};

/** The value of an expression made only of primitives, as `{ value }`, or undefined. */
function evaluate(node) {
  const expression = unwrap(node);

  return evaluators[expression?.type]?.(expression);
}

// Not a property, because a getter can return something else on each read.
const isReference = ({ type }) => type === 'Identifier' || type === 'ThisExpression';

/** Whether two expressions are always equal, always different, or undefined if it depends. */
function compare(sourceCode, [left, right], isDeep) {
  if (!left || !right) {
    return undefined;
  }

  const [a, b] = [evaluate(left), evaluate(right)];

  if (a && b) {
    return Object.is(a.value, b.value);
  }

  const [subject, expected] = [unwrap(left), unwrap(right)];
  const isSame = sourceCode.getText(subject) === sourceCode.getText(expected);

  return isSame && (isReference(subject) || (isDeep && isConstant(subject))) ? true : undefined;
}

const unary = {
  isFalse: (value) => value === false,
  isTrue: (value) => value === true,
  ok: Boolean,
  toBeDefined: (value) => value !== undefined,
  toBeFalsy: (value) => !value,
  toBeNull: (value) => value === null,
  toBeTruthy: Boolean,
  toBeUndefined: (value) => value === undefined,
};

const equality = { toBe: false, toEqual: true, toStrictEqual: true };

const assertEquality = {
  deepEqual: true,
  deepStrictEqual: true,
  equal: false,
  strictEqual: false,
};

/** Whether a check on one value, such as `toBeTruthy`, always passes. */
function passes(check, subject) {
  const known = evaluate(subject);

  return check && known ? check(known.value) : undefined;
}

/** The matcher called on `expect(…)`, and whether `.not` comes before it. */
function findMatcher({ parent }) {
  const isNegated = parent.property?.name === 'not';
  const member = isNegated ? parent.parent : parent;
  const call = member.parent;

  return member.type === 'MemberExpression' && call?.callee === member
    ? { call, isNegated, name: member.property.name }
    : undefined;
}

/** Assertions that pass whatever the code does. */
export const noTautologicalAssertionRule = {
  createOnce(context) {
    const report = (node) => context.report({ messageId: 'alwaysPasses', node });

    const checkExpect = (node) => {
      const matcher = findMatcher(node);
      const [subject] = node.arguments;

      if (!matcher || !subject) {
        return;
      }

      const { call, isNegated, name } = matcher;

      const result = Object.hasOwn(equality, name)
        ? compare(context.sourceCode, [subject, call.arguments[0]], equality[name])
        : passes(unary[name], subject);

      // One that always fails marks code that shouldn't be reached.
      if (result === !isNegated) {
        report(call);
      }
    };

    const checkAssert = (node, name) => {
      const [subject, expected] = node.arguments;

      const result = Object.hasOwn(assertEquality, name)
        ? compare(context.sourceCode, [subject, expected], assertEquality[name])
        : passes(unary[name], subject);

      if (result === true) {
        report(node);
      }
    };

    return {
      before: () => !typeTest.test(context.filename),
      CallExpression(node) {
        const { name, object, property } = node.callee;

        if (name === 'expect') {
          checkExpect(node);
        } else if (name === 'assert') {
          checkAssert(node, 'ok');
        } else if (object?.name === 'assert') {
          checkAssert(node, property.name);
        }
      },
    };
  },
  meta: {
    docs: { description: 'Disallow assertions that pass whatever the code does.' },
    messages: {
      alwaysPasses:
        'This passes whatever the code does. Assert on a result of the code under test, against a value worked out separately.',
    },
    type: 'problem',
  },
};
