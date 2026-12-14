## React 组件约定

- 封装组件时，只解构当前层需要消费或转换的属性，其余属性用 `{...props}` 透传给对应的底层组件。避免逐个取出 `ref`、`onBlur`、`className` 等属性再原样传回。
- 透传属性的类型优先从 `ComponentProps<typeof 底层组件>` 继承，用 `Omit` 排除需要重新定义的属性。特定场景的样式由调用方通过 `className` 设置。
