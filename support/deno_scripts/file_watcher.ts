const dirToWatch = "./";

await Deno.mkdir(dirToWatch, { recursive: true });

async function watchDirectory() {
  const watcher = Deno.watchFs(dirToWatch);

  console.log(`Watching for file changes in ${dirToWatch}...`);

  for await (const event of watcher) {
    for (const path of event.paths) {
      if (event.kind === "create") {
        console.log(`New file added: ${path}`);
        try {
          const command = new Deno.Command("wc", {
            args: ["-l", path],
            stdout: "piped",
            stderr: "piped",
          });

          const { stdout, stderr } = await command.output();

          if (stderr.length > 0) {
            console.error(
              `Error in shell command: ${new TextDecoder().decode(stderr)}`,
            );
          } else {
            console.log(new TextDecoder().decode(stdout));
          }
        } catch (err) {
          console.error(`Error executing shell command: ${err.message}`);
        }
      }
    }
  }
}

export default watchDirectory();
