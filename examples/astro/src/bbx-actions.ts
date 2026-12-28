/** The logic behind the documents, in the browser: they only name it, `action=favorites.add`. */
export const actions = {
  "favorites.add": (id: unknown) => {
    document.querySelector("[role=status]")!.textContent = `Added ${id}`;
  },
};
