export class DomUtils {
  /**
   * Scroll an element into the viewport.
   */
  static scrollIntoView(element: Element, options: ScrollIntoViewOptions = { behavior: 'smooth', block: 'end' }): void {
    element.scrollIntoView(options);
  }
}
