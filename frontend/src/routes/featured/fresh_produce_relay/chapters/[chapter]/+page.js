import { error } from "@sveltejs/kit";
import { chapters } from "../../chapters.js";

export function entries() {
  return chapters.map(({ id }) => ({ chapter: id }));
}

/** @type {import("./$types").PageLoad} */
export function load({ params }) {
  const index = chapters.findIndex(({ id }) => id === params.chapter);
  if (index === -1) error(404, "指定された章が見つかりません。");

  return {
    chapter: chapters[index],
    previous: chapters[index - 1],
    next: chapters[index + 1],
  };
}
