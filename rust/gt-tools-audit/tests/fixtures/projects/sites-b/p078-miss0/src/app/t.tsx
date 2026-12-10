ngOnInit() {
  this.s.pipe(takeUntilDestroyed()).subscribe(x => 1);
}
