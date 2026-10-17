export default function shallowEqual<T>(left: T, right: T) {
  if (Object.is(left, right)) return true

  if (
    left === null ||
    right === null ||
    typeof left !== "object" ||
    typeof right !== "object"
  ) {
    return false
  }

  const leftRecord = left as Record<string, unknown>
  const rightRecord = right as Record<string, unknown>
  const leftKeys = Object.keys(leftRecord)
  const rightKeys = Object.keys(rightRecord)
  if (leftKeys.length !== rightKeys.length) return false

  return leftKeys.every((key) =>
    Object.prototype.hasOwnProperty.call(right, key) &&
    Object.is(leftRecord[key], rightRecord[key]),
  )
}
