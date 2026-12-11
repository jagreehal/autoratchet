import { findInside, isProductionFile, isUndefined, nameOf, unwrap } from '../shared/syntax.js';

const code =
  '(?:code|file|implementation|functions?|components?|class|logic|methods?|handlers?|routes?|tests?|cases|config|imports|exports|styles?|types)';

const elided = `(?:(?:the )?rest of (?:the |your )?${code}|(?:existing|previous|original|other|remaining) ${code})`;

const unchanged =
  '(?:(?:remains?|stays?|is|are) )?(?:the same|unchanged|as is|as before|(?:goes? )?here|omitted(?: for brevity)?|for brevity)';

// Comments that stand in for code: "... rest of the code", "existing methods unchanged" and
// "your logic here".
const elisions = [
  new RegExp(String.raw`^(?:\.{3}|…) ?\(?${elided}(?: ${unchanged})?[ .…)]*$`, 'i'),
  new RegExp(String.raw`^${elided} ${unchanged}[ .…)]*$`, 'i'),
  /^(?:todo:? )?(?:add |insert |put |write )?your (?:own )?(?:code|logic|implementation) (?:goes )?here\b/i,
];

// A TODO has to name the missing work: an empty function can have an unrelated one.
const unfinished =
  /\b(?:todo|fixme)\b.{0,20}\b(?:implement|add|write|finish|complete)|^todo\W*$|\b(?:not (?:yet )?implemented|implement (?:this|me|later)|placeholder|needs? (?:an )?implementation|in a real (?:app|application|implementation|system|world))\b/i;

const notImplemented =
  /^(?!.*\b(?:subclass|overrid|derived))(?:(?:method|function|feature|this) )?(?:is )?(?:not (?:yet )?implemented|unimplemented|todo|implement me)\b/i;

const textOf = ({ value }) =>
  value
    .replaceAll(/^\s*\* ?/gm, '')
    .replaceAll(/\s+/g, ' ')
    .trim();

const trivial = {
  ArrayExpression: ({ elements }) => elements.length === 0,
  Identifier: (node) => isUndefined(node),
  Literal: ({ raw }) => ['""', "''", '0', 'false', 'null', 'true'].includes(raw),
  ObjectExpression: ({ properties }) => properties.length === 0,
};

/** Whether a function's body does nothing, or only returns an empty value or a boolean. */
function isTrivial({ body }) {
  const [statement] = body;

  if (statement === undefined) {
    return true;
  }

  const value = unwrap(statement.argument);

  return (
    body.length === 1 &&
    statement.type === 'ReturnStatement' &&
    (!value || trivial[value.type]?.(value) === true)
  );
}

/** Whether a subclass is meant to replace a method. */
function isBaseMethod(sourceCode, fn) {
  const { abstract, id, superClass } = fn.parent.parent?.parent ?? {};

  // Only a class has `superClass`, which is null without one.
  if (superClass === undefined) {
    return false;
  }

  const isDocumented = sourceCode
    .getCommentsBefore(fn.parent)
    .some(({ value }) => /@(?:abstract|virtual)\b/.test(value));

  const isExtended = ['ClassDeclaration', 'ClassExpression']
    .flatMap((type) => findInside(sourceCode, sourceCode.ast, type))
    .some((other) => other.superClass?.name === id?.name);

  return (
    abstract === true || /^(?:Abstract|Base)|Base$/.test(id?.name) || isDocumented || isExtended
  );
}

/** Whether a statement throws an error that says the code isn't written. */
function isUnwritten({ argument, type }) {
  const [message] = argument?.arguments ?? [];
  const text = message?.quasis?.[0].value.cooked ?? message?.value;

  return (
    type === 'ThrowStatement' &&
    (/^NotImplemented(?:Error|Exception)?$/.test(argument.callee?.name) ||
      notImplemented.test(text))
  );
}

/** Code that was left out, or stubbed, and reported as finished. */
export const noPlaceholderImplementationRule = {
  createOnce(context) {
    const checkFunction = (node) => {
      const { sourceCode } = context;
      const { body } = node;

      if (body?.type !== 'BlockStatement') {
        return;
      }

      const data = { name: nameOf(node) };
      const [statement] = body.body;

      if (body.body.length === 1 && isUnwritten(statement) && !isBaseMethod(sourceCode, node)) {
        context.report({ data, messageId: 'notImplemented', node: statement });
      }

      const comment = isTrivial(body)
        ? sourceCode.getCommentsInside(body).find((other) => unfinished.test(textOf(other)))
        : undefined;

      if (comment !== undefined) {
        context.report({ data, loc: comment.loc, messageId: 'stub' });
      }
    };

    return {
      ArrowFunctionExpression: checkFunction,
      before: () => isProductionFile(context),
      FunctionDeclaration: checkFunction,
      FunctionExpression: checkFunction,
      Program() {
        for (const comment of context.sourceCode.getAllComments()) {
          if (elisions.some((pattern) => pattern.test(textOf(comment)))) {
            context.report({ loc: comment.loc, messageId: 'elided' });
          }
        }
      },
    };
  },
  meta: {
    docs: { description: 'Disallow stubs and comments that stand in for missing code.' },
    messages: {
      elided:
        'This comment stands in for code that is missing. Restore the code from version control, or write it.',
      notImplemented:
        '`{{name}}` only throws "not implemented", so every call fails. Write it, or remove it and its callers.',
      stub: '`{{name}}` is a stub: callers get an answer it never worked out. Write it, or tell the user it is unfinished.',
    },
    type: 'problem',
  },
};
