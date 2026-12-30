import { LogoImage } from "@/components/logo";
import InstanceAbout from "./about";
import RequestStats from "./chart";
import Examples from "./example";

export default function Home() {
  return (
    <main className="@container min-w-0 flex-1 overflow-y-auto">
      <div className="mx-auto max-w-5xl px-5 py-8 @2xl:px-12 @2xl:py-16">
        <header className="flex flex-col gap-5 @2xl:flex-row @2xl:items-center @2xl:gap-7">
          <LogoImage className="size-20 rounded-2xl @2xl:size-28 @2xl:rounded-3xl" />
          <div>
            <h1 className="text-4xl font-semibold tracking-tight @2xl:text-5xl">Yaniko</h1>
            <p className="mt-3 max-w-lg leading-6 text-muted-foreground">
              A self-hosted API mock server. Define responses in a URL, test your client and inspect each exchange.
            </p>
          </div>
        </header>

        <InstanceAbout />
        <Examples />
        <RequestStats />
      </div>
    </main>
  );
}
