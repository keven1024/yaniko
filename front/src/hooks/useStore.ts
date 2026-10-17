import { useStoreWithEqualityFn } from "zustand/traditional"
import { createStore, type StoreApi } from "zustand/vanilla"
import _ from "lodash"
import shallowEqual from "../utils/shallowEqual"
import type { DialogState } from "../components/global-dialog"

export type AppState = {
  dialog: DialogState[]
}

type Store = StoreApi<AppState> & {
  _set: (path: string, value: unknown) => void
  _get: (path: string) => unknown
}

const initialState: AppState = {
  dialog: [],
}

const store = createStore<AppState>(() => initialState) as Store

function useStore<T = unknown>(
  selector: string | ((state: AppState) => T),
  equalityFn: (left: T, right: T) => boolean = shallowEqual,
): T {
  const stateSelector = typeof selector === "string"
    ? (state: AppState) => _.get(state, selector) as T
    : selector

  return useStoreWithEqualityFn(store, stateSelector, equalityFn)
}

const getStore = (path: string) => _.get(store.getState(), path)

const setStore = (path: string, value: unknown) => {
  store.setState((state) => {
    const nextState = _.cloneDeep(state)
    const nextValue = typeof value === "function"
      ? (value as (currentValue: unknown) => unknown)(_.get(state, path))
      : value

    return _.set(nextState, path, nextValue)
  })
}

Object.assign(store, { _get: getStore, _set: setStore })

export const useAppStore = useStore

export { store, useStore }
