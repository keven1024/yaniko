"use client"
import { useState } from "react";
import { Button, buttonVariants } from "./ui/button";
import type { VariantProps } from "class-variance-authority";
import { Loader2Icon } from "lucide-react";
import { cn } from "../lib/utils";
import _ from "lodash";

const AsyncButton = (props: React.ComponentProps<"button"> & VariantProps<typeof buttonVariants> & { asChild?: boolean } & { onClick: (event: React.MouseEvent<HTMLButtonElement>) => Promise<void>, loading?: boolean }) => {
    const { onClick = _.noop, children, disabled, className, loading = false, ...rest } = props || {};
    const [isLoading, setIsLoading] = useState(loading);
    return <Button {...{
        onClick: async (e: React.MouseEvent<HTMLButtonElement>) => {
            try {
                setIsLoading(true);
                await onClick(e);
            } catch (error) {
                if(error as unknown as Error && error === "用户关闭弹窗"){
                    return;
                }
                console.error(error);
            } finally {
                setIsLoading(false);
            }
        },
        className: cn("transition-all duration-300 ease-out cursor-pointer", className),
        disabled: isLoading || disabled,
        ...rest,
    }}>
        <>
            {isLoading && <Loader2Icon className="animate-spin" />}
            {(!isLoading || rest?.size !== 'icon') && children}
        </>
    </Button>;
}

export default AsyncButton;
