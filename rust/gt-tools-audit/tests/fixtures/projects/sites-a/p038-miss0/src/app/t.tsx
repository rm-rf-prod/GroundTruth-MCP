useEffect(() => {
  window.addEventListener('x', f);
  return () => window.removeEventListener('x', f);
}, []);
