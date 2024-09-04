const API_URL = "https://jsonplaceholder.typicode.com/posts";

async function fetchData(url: string): Promise<void> {
  try {
    const response = await fetch(url);
    const data = await response.json();

    console.log("Fetched data successfully.");

    const titles = data.map((post: { title: string }) => post.title).join("\n");

    await Deno.writeTextFile("titles.txt", titles);
    console.log("Data has been saved to titles.txt");
  } catch (err) {
    console.error("Failed to fetch data: ", err.message);
  }
}

fetchData(API_URL);
